//! Handler CPSock dos comandos de GM (`MessageWhisper` ao alvo `gm`, prefixo `+`).
//!
//! Gate: feature flag `gm-commands` (`WYD_SERVER_GM_COMMANDS=1`) + conta com
//! papel `moderator`/`admin` em `game.account.role` (`atributos_de_chat.staff`).
//! Toda ação é auditada no log com sessão, conta, comando e resultado, sem
//! segredo nem texto livre de mensagem.

mod ajuste;
mod auditoria;
mod deslocamento;

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::payload::MessageWhisper;

use crate::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessaoAberta, SessoesDoCanal};
use crate::dominio::gm::{self, ComandoGm, RecusaGm};

use super::conexao::Escritor;
use super::resposta;
use super::servidor::log;
use super::visibilidade::CentralDeCena;
use super::Erro;
use auditoria::{auditar, nome_do_comando};
use deslocamento::mover_para;

pub(super) fn tratar(
    escritor: &Escritor,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<&SessaoAberta>,
    slot_em_cena: Option<i16>,
    key_word: u8,
    whisper: &MessageWhisper,
    cena: Option<&CentralDeCena>,
) -> Result<(), Erro> {
    let (Some(sessoes), Some(aberta)) = (sessoes, aberta) else {
        return Ok(());
    };
    let sessao = aberta.session_id;
    if slot_em_cena.is_none() {
        return recusar(escritor, key_word, sessao, "sem_personagem");
    }
    let Some(cena) = cena else {
        return recusar(escritor, key_word, sessao, "sem_cena");
    };
    if !sessoes.gm_habilitado() {
        return recusar(escritor, key_word, sessao, "flag_desligada");
    }
    let comando = match gm::interpretar(whisper.text_bytes()) {
        Ok(comando) => comando,
        Err(erro) => {
            log(
                "info",
                "login",
                &format!(
                    "result=gm_recusado sessao={} motivo=parse recusa={:?}",
                    sessao.get(),
                    match &erro {
                        RecusaGm::Desconhecido(nome) => nome.as_str(),
                        outro => outro.mensagem(),
                    }
                ),
            );
            return painel(escritor, key_word, erro.mensagem());
        }
    };
    let Some(personagem) = cena.personagem_da_sessao(sessao) else {
        return recusar(escritor, key_word, sessao, "sem_personagem_em_cena");
    };
    match sessoes.equipe_do_personagem(personagem.character_id, aberta.account_id) {
        Ok(true) => {}
        Ok(false) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=gm_recusado sessao={} conta={} personagem={} motivo=sem_permissao",
                    sessao.get(),
                    aberta.account_id.get(),
                    personagem.character_id.get()
                ),
            );
            return painel(escritor, key_word, "GM: sem permissao");
        }
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=gm_recusado sessao={} motivo=atributos erro={erro}",
                    sessao.get()
                ),
            );
            return painel(escritor, key_word, "GM: falha ao validar permissao");
        }
    }
    executar(
        escritor,
        sessoes,
        aberta,
        key_word,
        cena,
        &personagem,
        comando,
    )
}

fn recusar(escritor: &Escritor, key_word: u8, sessao: SessionId, motivo: &str) -> Result<(), Erro> {
    log(
        "warn",
        "login",
        &format!("result=gm_recusado sessao={} motivo={motivo}", sessao.get()),
    );
    painel(escritor, key_word, "GM: comando indisponivel")
}

fn painel(escritor: &Escritor, key_word: u8, texto: &str) -> Result<(), Erro> {
    resposta::responder_mensagem_painel(escritor, key_word, texto)
}

fn executar(
    escritor: &Escritor,
    sessoes: &SessoesDoCanal,
    aberta: &SessaoAberta,
    key_word: u8,
    cena: &CentralDeCena,
    personagem: &wyd_core::modelo::personagem::PersonagemResumo,
    comando: ComandoGm,
) -> Result<(), Erro> {
    let sessao = aberta.session_id;
    let nome_comando = nome_do_comando(&comando);
    match comando {
        ComandoGm::Teleport { x, y } => mover_para(
            escritor,
            sessoes,
            aberta,
            key_word,
            cena,
            "teleport",
            Ponto::novo(x, y),
        ),
        ComandoGm::Goto { alvo } => {
            let Some((_, destino)) = cena.sessao_por_nome(&alvo) else {
                auditar(aberta, sessao, "goto", "alvo_ausente", None);
                return painel(escritor, key_word, "GM: alvo nao encontrado");
            };
            mover_para(
                escritor, sessoes, aberta, key_word, cena, "goto", destino,
            )
        }
        ComandoGm::Set { campo, valor } => {
            let ajuste = match ajuste::de_set(campo, valor, personagem) {
                Ok(ajuste) => ajuste,
                Err(mensagem) => {
                    auditar(aberta, sessao, "set", "valor_invalido", None);
                    return painel(escritor, key_word, mensagem);
                }
            };
            aplicar(escritor, sessoes, aberta, key_word, cena, &ajuste, "set")
        }
        ComandoGm::Item { index, qty } => {
            let ajuste = match ajuste::de_item(index, qty, personagem) {
                Ok(ajuste) => ajuste,
                Err(mensagem) => {
                    auditar(aberta, sessao, "item", "mochila_cheia", None);
                    return painel(escritor, key_word, mensagem);
                }
            };
            aplicar(escritor, sessoes, aberta, key_word, cena, &ajuste, "item")?;
            if let Some(mudanca) = &ajuste.item {
                let slot = i16::from(mudanca.slot.saturating_sub(16));
                let item = mudanca.after.unwrap_or_default();
                super::resposta_comercio::responder_send_item_carry(
                    escritor,
                    key_word,
                    super::selecao::client_id(sessao),
                    slot,
                    item,
                    personagem.class,
                )?;
            }
            Ok(())
        }
        ComandoGm::Heal => {
            let ajuste = wyd_core::modelo::gm::GmAjuste {
                hp: Some(personagem.hp_max),
                mp: Some(personagem.mp_max),
                ..Default::default()
            };
            aplicar(escritor, sessoes, aberta, key_word, cena, &ajuste, "heal")
        }
        ComandoGm::Notice { texto } => {
            let destinos = cena.anunciar_painel_gm(&format!("[GM] {texto}"));
            log(
                "info",
                "login",
                &format!(
                    "result=gm_comando sessao={} conta={} comando=notice resultado=ok destinos={destinos}",
                    sessao.get(),
                    aberta.account_id.get()
                ),
            );
            painel(escritor, key_word, "GM: aviso enviado")
        }
        ComandoGm::Save => {
            auditar(aberta, sessao, "save", "ok", None);
            painel(escritor, key_word, "GM: estado persistido")
        }
    }
    .inspect_err(|_erro| {
        log(
            "warn",
            "login",
            &format!(
                "result=gm_comando sessao={} comando={nome_comando} resultado=erro",
                sessao.get()
            ),
        );
    })
}

fn aplicar(
    escritor: &Escritor,
    sessoes: &SessoesDoCanal,
    aberta: &SessaoAberta,
    key_word: u8,
    cena: &CentralDeCena,
    ajuste: &wyd_core::modelo::gm::GmAjuste,
    comando: &str,
) -> Result<(), Erro> {
    let sessao = aberta.session_id;
    let Some(personagem) = cena.personagem_da_sessao(sessao) else {
        return painel(escritor, key_word, "GM: personagem ausente");
    };
    match sessoes.aplicar_gm(sessao, aberta.account_id, personagem.character_id, ajuste) {
        Ok(()) => {}
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=gm_comando sessao={} conta={} comando={comando} resultado=persistencia_recusada erro={erro}",
                    sessao.get(),
                    aberta.account_id.get()
                ),
            );
            if matches!(
                erro,
                ErroSessaoPersistida::Persistencia(
                    wyd_core::porta::core_repository::StoreError::CommitUncertain
                )
            ) {
                return Err(Erro::Persistencia(format!("gm incerto: {erro}")));
            }
            return painel(escritor, key_word, "GM: falha ao persistir");
        }
    }
    let Some(updated) = cena.aplicar_ajuste_gm(sessao, ajuste) else {
        auditar(aberta, sessao, comando, "cena_ausente", None);
        return painel(escritor, key_word, "GM: cena indisponivel");
    };
    cena.anunciar_ajuste_gm(sessao);
    super::resposta_comercio::responder_update_etc(
        escritor,
        key_word,
        super::selecao::client_id(sessao),
        &updated,
    )?;
    auditar(aberta, sessao, comando, "ok", None);
    painel(escritor, key_word, "GM: ok")
}
