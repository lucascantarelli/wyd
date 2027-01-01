//! Handler CPSock dos comandos de GM (`MessageWhisper` ao alvo `gm`, `/gm <comando>`).
//!
//! Gate: feature flag `gm-commands` (`WYD_SERVER_GM_COMMANDS=1`) + conta com
//! papel `moderator`/`admin` em `game.account.role` (`atributos_de_chat.staff`).
//! Toda ação é auditada no log com sessão, conta, comando e resultado, sem
//! segredo nem texto livre de mensagem.

mod ajuste;
mod auditoria;
mod deslocamento;
mod execucao;
mod extra;

use wyd_core::modelo::id::SessionId;
use wyd_protocol::payload::MessageWhisper;

use crate::aplicacao::sessao_persistida::{SessaoAberta, SessoesDoCanal};
use crate::dominio::gm::{self, RecusaGm};

use super::conexao::Escritor;
use super::resposta;
use super::servidor::log;
use super::visibilidade::CentralDeCena;
use super::Erro;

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
    execucao::executar(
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
