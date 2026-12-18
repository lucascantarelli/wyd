//! Composição dos cenários de jogo da CLI (`login` e `movimento`, `B5`).
//!
//! Lê a credencial de teste pelo bootstrap, monta o cliente CPSock e o relógio
//! local e entrega as portas à aplicação. A senha não entra em relatório nem em
//! mensagem de erro.

use std::process::ExitCode;
use std::time::Duration;

use crate::adaptador::ambiente::local::AmbienteLocal;
use crate::adaptador::cliente::cpsock::ClienteCpsock;
use crate::adaptador::relatorio::texto;
use crate::aplicacao::{executar_login, executar_movimento};
use crate::bootstrap::configuracao;
use crate::modelo::cenario::{CenarioLogin, CenarioMovimento};
use crate::porta::ambiente::Alvo;
use crate::porta::saida_relatorio::PortaDeSaidaRelatorio;

const PRAZO: Duration = Duration::from_secs(2);
const TICK_PADRAO: u32 = 1;

/// `login`: uma autenticação CPSock com a credencial configurada, esperando aceite.
pub fn login(alvo: Alvo) -> ExitCode {
    let (conta, senha) = match credencial() {
        Ok(valor) => valor,
        Err(codigo) => return codigo,
    };
    let cliente = ClienteCpsock::novo(alvo);
    let ambiente = AmbienteLocal::novo(alvo);
    let relatorio = executar_login::executar(
        &cliente,
        &conta,
        &senha,
        CenarioLogin {
            esperado_aceito: true,
        },
        PRAZO,
        &ambiente,
    );
    publicar(
        &ambiente,
        texto::formatar_login(&relatorio),
        relatorio.passou(),
    )
}

/// `movimento <slot> <x> <y>`: login, seleção da vaga e um passo `Action`.
pub fn movimento(alvo: Alvo, mut args: impl Iterator<Item = String>) -> ExitCode {
    let (Some(slot), Some(x), Some(y)) = (args.next(), args.next(), args.next()) else {
        return erro_uso("movimento <slot> <x> <y>");
    };
    let (Ok(slot), Ok(x), Ok(y)) = (slot.parse::<i16>(), x.parse::<i16>(), y.parse::<i16>()) else {
        return erro_uso("movimento <slot> <x> <y>");
    };
    let (conta, senha) = match credencial() {
        Ok(valor) => valor,
        Err(codigo) => return codigo,
    };
    let cliente = ClienteCpsock::novo(alvo);
    let ambiente = AmbienteLocal::novo(alvo);
    let relatorio = executar_movimento::executar(
        &cliente,
        &conta,
        &senha,
        CenarioMovimento {
            slot,
            tick: TICK_PADRAO,
            destino_x: x,
            destino_y: y,
            esperado_concluido: true,
        },
        PRAZO,
        &ambiente,
    );
    publicar(
        &ambiente,
        texto::formatar_movimento(&relatorio),
        relatorio.passou(),
    )
}

fn publicar(ambiente: &AmbienteLocal, texto: String, passou: bool) -> ExitCode {
    ambiente.escrever(&texto);
    if passou {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn credencial() -> Result<(String, String), ExitCode> {
    configuracao::credencial_do_ambiente().map_err(|erro| {
        eprintln!("evento=erro motivo=credencial erro={erro}");
        ExitCode::FAILURE
    })
}

fn erro_uso(uso: &str) -> ExitCode {
    eprintln!("evento=erro motivo=uso uso=\"{uso}\"");
    ExitCode::FAILURE
}
