//! Gate de ações de jogo pelas regras do canal (`canal_regras`).
//!
//! O CPSock reconhece os opcodes de PvP e de loja pessoal antes de qualquer
//! handler de jogo e recusa a ação quando o papel do canal não a permite. O
//! combate tem handler próprio depois do gate (`selecao::ataque`); a loja
//! pessoal ainda não tem handler e o gate fecha a superfície de fio sem inventar
//! pacote.

use wyd_protocol::wire::opcode::Opcode;

use crate::aplicacao::sessao_persistida::SessaoAberta;
use crate::dominio::canal_regras::RegrasDoCanal;

use super::conexao::Escritor;
use super::leitura::Pedido;
use super::resposta;
use super::servidor::log;
use super::Erro;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AcaoDeJogo {
    Pvp,
    LojaPessoal,
}

impl AcaoDeJogo {
    fn nome(self) -> &'static str {
        match self {
            Self::Pvp => "pvp",
            Self::LojaPessoal => "loja_pessoal",
        }
    }

    fn recusa(self) -> &'static str {
        match self {
            Self::Pvp => "PvP indisponivel neste canal",
            Self::LojaPessoal => "Loja pessoal permitida apenas no canal verde",
        }
    }
}

fn acao_do_opcode(opcode: Opcode) -> Option<AcaoDeJogo> {
    match opcode {
        Opcode::Attack
        | Opcode::AttackOne
        | Opcode::AttackTwo
        | Opcode::PKMode
        | Opcode::ReqRanking => Some(AcaoDeJogo::Pvp),
        Opcode::SendAutoTrade | Opcode::ReqTradeList | Opcode::ReqBuy | Opcode::CreateMobTrade => {
            Some(AcaoDeJogo::LojaPessoal)
        }
        _ => None,
    }
}

fn permitida(regras: RegrasDoCanal, acao: AcaoDeJogo) -> bool {
    match acao {
        AcaoDeJogo::Pvp => regras.pvp_permitido(true),
        AcaoDeJogo::LojaPessoal => regras.loja_pessoal_permitida(),
    }
}

/// Recusa no fio a ação de jogo que o papel do canal não permite.
///
/// Devolve `true` quando a ação foi bloqueada e a resposta já foi enviada.
/// Opcodes sem relação com PvP/loja pessoal seguem o fluxo tolerante existente.
pub(super) fn bloquear(
    escritor: &Escritor,
    aberta: Option<&SessaoAberta>,
    pedido: &Pedido,
) -> Result<bool, Erro> {
    let Some(opcode) = pedido.opcode else {
        return Ok(false);
    };
    let Some(acao) = acao_do_opcode(opcode) else {
        return Ok(false);
    };
    let Some(aberta) = aberta else {
        log(
            "warn",
            "login",
            &format!(
                "result=acao_recusada motivo=sessao_ausente acao={} opcode={:#06x}",
                acao.nome(),
                opcode.wire()
            ),
        );
        resposta::responder_mensagem_painel(escritor, pedido.key_word, acao.recusa())?;
        return Ok(true);
    };
    let regras = RegrasDoCanal::do_papel(aberta.papel);
    if permitida(regras, acao) {
        return Ok(false);
    }
    log(
        "warn",
        "login",
        &format!(
            "result=acao_recusada sessao={} papel={} acao={} opcode={:#06x}",
            aberta.session_id.get(),
            aberta.papel.como_str(),
            acao.nome(),
            opcode.wire()
        ),
    );
    resposta::responder_mensagem_painel(escritor, pedido.key_word, acao.recusa())?;
    Ok(true)
}
