//! Comandos extras de GM: alvos, mute, snoop, summon, criação de mob e persistência imediata.

use wyd_core::modelo::id::SessionId;
use wyd_core::porta::core_repository::StoreError;

use crate::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessaoAberta, SessoesDoCanal};

use super::super::conexao::Escritor;
use super::super::servidor::log;
use super::super::visibilidade::CentralDeCena;
use super::super::Erro;
use super::auditoria::auditar;
use super::painel;

fn registrar_falha(
    escritor: &Escritor,
    aberta: &SessaoAberta,
    sessao: SessionId,
    key_word: u8,
    comando: &str,
    erro: &ErroSessaoPersistida,
) -> Result<(), Erro> {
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
    painel(escritor, key_word, "GM: falha ao persistir")
}

pub(super) fn salvar(
    escritor: &Escritor,
    sessoes: &SessoesDoCanal,
    aberta: &SessaoAberta,
    key_word: u8,
) -> Result<(), Erro> {
    let sessao = aberta.session_id;
    match sessoes.persistir_gm(sessao) {
        Ok(()) => {
            auditar(aberta, sessao, "save", "ok", None);
            painel(escritor, key_word, "GM: estado persistido")
        }
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=gm_comando sessao={} conta={} comando=save resultado=persistencia_recusada erro={erro}",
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
            painel(escritor, key_word, "GM: falha ao persistir")
        }
    }
}

pub(super) fn kick(
    escritor: &Escritor,
    aberta: &SessaoAberta,
    key_word: u8,
    cena: &CentralDeCena,
    alvo: &str,
) -> Result<(), Erro> {
    let sessao = aberta.session_id;
    if cena.encerrar_sessao_por_nome(alvo).is_some() {
        auditar(aberta, sessao, "kick", "ok", None);
        painel(escritor, key_word, "GM: alvo expulso")
    } else {
        auditar(aberta, sessao, "kick", "alvo_ausente", None);
        painel(escritor, key_word, "GM: alvo nao encontrado")
    }
}

pub(super) fn mute(
    escritor: &Escritor,
    sessoes: &SessoesDoCanal,
    aberta: &SessaoAberta,
    key_word: u8,
    alvo: &str,
    ativo: bool,
) -> Result<(), Erro> {
    let sessao = aberta.session_id;
    if sessoes.definir_mudo_global(alvo, ativo) {
        auditar(aberta, sessao, "mute", "ok", None);
        let texto = if ativo {
            "GM: alvo silenciado"
        } else {
            "GM: alvo liberado"
        };
        painel(escritor, key_word, texto)
    } else {
        auditar(aberta, sessao, "mute", "alvo_ausente", None);
        painel(escritor, key_word, "GM: alvo nao encontrado")
    }
}

pub(super) fn snoop(
    escritor: &Escritor,
    sessoes: &SessoesDoCanal,
    aberta: &SessaoAberta,
    key_word: u8,
    alvo: &str,
) -> Result<(), Erro> {
    let sessao = aberta.session_id;
    match sessoes.alternar_snoop(sessao, alvo) {
        Some(ativo) => {
            auditar(aberta, sessao, "snoop", "ok", None);
            let texto = if ativo {
                "GM: snoop ligado"
            } else {
                "GM: snoop desligado"
            };
            painel(escritor, key_word, texto)
        }
        None => {
            auditar(aberta, sessao, "snoop", "alvo_ausente", None);
            painel(escritor, key_word, "GM: alvo nao encontrado")
        }
    }
}

pub(super) fn allsummon(
    escritor: &Escritor,
    sessoes: &SessoesDoCanal,
    aberta: &SessaoAberta,
    key_word: u8,
    cena: &CentralDeCena,
) -> Result<(), Erro> {
    let sessao = aberta.session_id;
    let Some(destino) = cena.posicao_da_sessao(sessao) else {
        auditar(aberta, sessao, "allsummon", "cena_ausente", None);
        return painel(escritor, key_word, "GM: cena indisponivel");
    };
    let mut trazidos = 0usize;
    for (alvo, escritor_alvo) in cena.sessoes_em_cena() {
        if alvo == sessao {
            continue;
        }
        if let Ok(teleporte) = sessoes.teleportar_personagem(alvo, destino) {
            let _ = super::super::teleporte::responder_action_de_viagem(
                &escritor_alvo,
                escritor_alvo.key_word(),
                alvo,
                teleporte,
                Some(cena),
            );
            trazidos += 1;
        }
    }
    log(
        "info",
        "login",
        &format!(
            "result=gm_comando sessao={} conta={} comando=allsummon resultado=ok destinos={trazidos}",
            sessao.get(),
            aberta.account_id.get()
        ),
    );
    painel(escritor, key_word, "GM: jogadores trazidos")
}

pub(super) fn create(
    escritor: &Escritor,
    aberta: &SessaoAberta,
    key_word: u8,
    cena: &CentralDeCena,
    mob_id: u16,
) -> Result<(), Erro> {
    let sessao = aberta.session_id;
    let Some(posicao) = cena.posicao_da_sessao(sessao) else {
        auditar(aberta, sessao, "create", "cena_ausente", None);
        return painel(escritor, key_word, "GM: cena indisponivel");
    };
    match cena.criar_mob_em_cena(mob_id, posicao) {
        Some(novo_id) => {
            log(
                "info",
                "login",
                &format!(
                    "result=gm_comando sessao={} conta={} comando=create resultado=ok mob={novo_id}",
                    sessao.get(),
                    aberta.account_id.get()
                ),
            );
            painel(escritor, key_word, "GM: mob criado")
        }
        None => {
            auditar(aberta, sessao, "create", "mob_ausente", None);
            painel(escritor, key_word, "GM: mob nao encontrado")
        }
    }
}

pub(super) fn aplicar_em_alvo(
    escritor: &Escritor,
    sessoes: &SessoesDoCanal,
    aberta: &SessaoAberta,
    key_word: u8,
    cena: &CentralDeCena,
    alvo: SessionId,
    ajuste: &wyd_core::modelo::gm::GmAjuste,
) -> Result<(), Erro> {
    let sessao = aberta.session_id;
    let dados = match sessoes.dados_da_sessao(alvo) {
        Ok(Some(dados)) => dados,
        Ok(None) => {
            auditar(aberta, sessao, "set", "alvo_ausente", None);
            return painel(escritor, key_word, "GM: alvo nao encontrado");
        }
        Err(erro) => {
            return registrar_falha(escritor, aberta, sessao, key_word, "set", &erro);
        }
    };
    let (conta, personagem) = dados;
    if let Err(erro) = sessoes.aplicar_gm(alvo, conta, personagem, ajuste) {
        return registrar_falha(escritor, aberta, sessao, key_word, "set", &erro);
    }
    let Some(updated) = cena.aplicar_ajuste_gm(alvo, ajuste) else {
        auditar(aberta, sessao, "set", "cena_ausente", None);
        return painel(escritor, key_word, "GM: cena indisponivel");
    };
    cena.anunciar_ajuste_gm(alvo);
    if let Some(escritor_alvo) = cena.escritor_da_sessao(alvo) {
        super::super::resposta_comercio::responder_update_etc(
            &escritor_alvo,
            escritor_alvo.key_word(),
            super::super::selecao::client_id(alvo),
            &updated,
        )?;
    }
    auditar(aberta, sessao, "set", "ok", None);
    painel(escritor, key_word, "GM: ok")
}
