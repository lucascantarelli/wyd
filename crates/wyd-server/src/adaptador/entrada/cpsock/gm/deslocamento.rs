//! Teleporte dos comandos de GM (`teleport` e `goto`).

use wyd_core::modelo::posicao::Ponto;

use crate::aplicacao::sessao_persistida::{SessaoAberta, SessoesDoCanal};

use super::super::conexao::Escritor;
use super::super::resposta;
use super::super::teleporte;
use super::super::visibilidade::CentralDeCena;
use super::super::Erro;
use super::auditoria::auditar;

pub(super) fn mover_para(
    escritor: &Escritor,
    sessoes: &SessoesDoCanal,
    aberta: &SessaoAberta,
    key_word: u8,
    cena: &CentralDeCena,
    comando: &str,
    destino: Ponto,
) -> Result<(), Erro> {
    let sessao = aberta.session_id;
    let coords = Some((destino.x, destino.y));
    let sucesso = if comando == "goto" {
        "GM: teleportado ao alvo"
    } else {
        "GM: teleportado"
    };
    match sessoes.teleportar_personagem(sessao, destino) {
        Ok(teleporte) => {
            teleporte::responder_action_de_viagem(
                escritor,
                key_word,
                sessao,
                teleporte,
                Some(cena),
            )?;
            auditar(aberta, sessao, comando, "ok", coords);
            resposta::responder_mensagem_painel(escritor, key_word, sucesso)
        }
        Err(_) => {
            auditar(aberta, sessao, comando, "mundo_recusou", coords);
            resposta::responder_mensagem_painel(escritor, key_word, "GM: teleporte recusado")
        }
    }
}
