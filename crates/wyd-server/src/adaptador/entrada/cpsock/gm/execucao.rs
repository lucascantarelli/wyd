//! Despacho dos comandos de GM já validados pelo domain e autorizados pelo handler.

use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::posicao::Ponto;
use wyd_core::porta::core_repository::StoreError;

use crate::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessaoAberta, SessoesDoCanal};
use crate::dominio::gm::ComandoGm;

use super::super::conexao::Escritor;
use super::super::servidor::log;
use super::super::visibilidade::CentralDeCena;
use super::super::Erro;
use super::auditoria::{auditar, nome_do_comando};
use super::deslocamento::mover_para;
use super::{extra, painel};

pub(super) fn executar(
    escritor: &Escritor,
    sessoes: &SessoesDoCanal,
    aberta: &SessaoAberta,
    key_word: u8,
    cena: &CentralDeCena,
    personagem: &PersonagemResumo,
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
            "move",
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
        ComandoGm::Set {
            alvo,
            campo,
            valor,
        } => {
            let (sessao_alvo, resumo_alvo) = match alvo {
                None => (sessao, personagem.clone()),
                Some(nome) => {
                    let Some((id, _)) = cena.sessao_por_nome(&nome) else {
                        auditar(aberta, sessao, "set", "alvo_ausente", None);
                        return painel(escritor, key_word, "GM: alvo nao encontrado");
                    };
                    let Some(resumo) = cena.personagem_da_sessao(id) else {
                        auditar(aberta, sessao, "set", "cena_ausente", None);
                        return painel(escritor, key_word, "GM: cena indisponivel");
                    };
                    (id, resumo)
                }
            };
            let ajuste = match super::ajuste::de_set(campo, valor, &resumo_alvo) {
                Ok(ajuste) => ajuste,
                Err(mensagem) => {
                    auditar(aberta, sessao, "set", "valor_invalido", None);
                    return painel(escritor, key_word, mensagem);
                }
            };
            if sessao_alvo == sessao {
                aplicar(
                    escritor, sessoes, aberta, key_word, cena, &ajuste, "set",
                )
            } else {
                extra::aplicar_em_alvo(escritor, sessoes, aberta, key_word, cena, sessao_alvo, &ajuste)
            }
        }
        ComandoGm::Item { index, qty } => {
            let ajuste = match super::ajuste::de_item(index, qty, personagem) {
                Ok(ajuste) => ajuste,
                Err(mensagem) => {
                    auditar(aberta, sessao, "item", "mochila_cheia", None);
                    return painel(escritor, key_word, mensagem);
                }
            };
            aplicar(
                escritor, sessoes, aberta, key_word, cena, &ajuste, "item",
            )?;
            if let Some(mudanca) = &ajuste.item {
                let slot = i16::from(mudanca.slot.saturating_sub(16));
                let item = mudanca.after.unwrap_or_default();
                super::super::resposta_comercio::responder_send_item_carry(
                    escritor,
                    key_word,
                    super::super::selecao::client_id(sessao),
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
            aplicar(
                escritor, sessoes, aberta, key_word, cena, &ajuste, "heal",
            )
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
        ComandoGm::Save => extra::salvar(escritor, sessoes, aberta, key_word),
        ComandoGm::Kick { alvo } => {
            extra::kick(escritor, aberta, key_word, cena, &alvo)
        }
        ComandoGm::Mute { alvo, ativo } => {
            extra::mute(escritor, sessoes, aberta, key_word, &alvo, ativo)
        }
        ComandoGm::Snoop { alvo } => {
            extra::snoop(escritor, sessoes, aberta, key_word, &alvo)
        }
        ComandoGm::AllSummon => {
            extra::allsummon(escritor, sessoes, aberta, key_word, cena)
        }
        ComandoGm::Create { mob_id } => {
            extra::create(escritor, aberta, key_word, cena, mob_id)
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
                ErroSessaoPersistida::Persistencia(StoreError::CommitUncertain)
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
    super::super::resposta_comercio::responder_update_etc(
        escritor,
        key_word,
        super::super::selecao::client_id(sessao),
        &updated,
    )?;
    auditar(aberta, sessao, comando, "ok", None);
    painel(escritor, key_word, "GM: ok")
}
