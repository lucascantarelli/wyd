//! Regras puras da troca de canal em jogo: token assinado, comando `/srv` e
//! leitura do campo `zero` do login.
//!
//! O token segue o formato legado de 10 campos decimais separados por espaço:
//! `*<alvo> <alvo> <slot> <exp_hi> <exp_lo> <mac0> <mac1> <mac2> <mac3> <slot>`.
//! O MAC é HMAC-SHA256 truncado em 16 hex (`4 x u16`) sobre conta em minúsculas,
//! grupo, slot, canal de destino e expiração.

use std::fmt;

use sha2::{Digest, Sha256};

use super::canal::MAX_CHANNEL;

mod token;
use token::{assinatura, ler_token};

/// Prefixo comum do token.
pub const PREFIXO: &str = "*";
/// Capacidade do campo `Enc` no `_MSG_DBCNFServerChange` e no `zero` do login.
pub const TAMANHO_TOKEN: usize = 52;
/// Validade do token em segundos.
pub const VALIDADE_SEGUNDOS: i64 = 120;

/// Claims autenticados por um token válido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Claims {
    /// Grupo do personagem/canal.
    pub grupo: i16,
    /// Canal de destino.
    pub canal: i16,
    /// Slot do personagem que o cliente deve selecionar.
    pub slot: i16,
    /// Expiração em segundos Unix.
    pub expira_em: i64,
}

/// Falha ao montar, ler ou verificar um token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroTroca {
    /// A chave de troca não está configurada.
    ChaveAusente,
    /// O token não segue o formato legado de 10 campos.
    FormatoInvalido,
    /// A assinatura HMAC não confere com conta/grupo/slot/canal/expiração.
    AssinaturaInvalida,
    /// O token expirou.
    Expirado,
    /// O canal do token difere do canal que está verificando.
    CanalDivergente,
    /// O slot do token está fora da faixa jogável.
    SlotInvalido,
}

impl fmt::Display for ErroTroca {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ChaveAusente => write!(f, "chave de troca ausente"),
            Self::FormatoInvalido => write!(f, "formato de token invalido"),
            Self::AssinaturaInvalida => write!(f, "assinatura de token invalida"),
            Self::Expirado => write!(f, "token expirado"),
            Self::CanalDivergente => write!(f, "canal do token divergente"),
            Self::SlotInvalido => write!(f, "slot do token invalido"),
        }
    }
}

impl std::error::Error for ErroTroca {}

/// Resultado de interpretar um `_MSG_MessageWhisper` como comando `/srv`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComandoSrv {
    /// Não é `/srv`; o sussurro deve ser ignorado.
    Ignorar,
    /// Uso incorreto ou número de canal inválido.
    AlvoInvalido,
    /// O jogador já está no canal pedido.
    MesmoCanal,
    /// Canal de destino válido.
    Destino(i16),
}

/// Entrada do campo `zero` do `_MSG_AccountLogin`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntradaDeToken<'a> {
    /// Campo sem token: login normal por senha.
    SemToken,
    /// Token em texto para verificação.
    Token(&'a str),
    /// Campo começa com `*`, mas não é UTF-8 válido.
    FormatoInvalido,
}

/// Monta o token assinado para a conta, grupo, slot e canal de destino.
///
/// # Errors
///
/// [`ErroTroca::ChaveAusente`] ou [`ErroTroca::FormatoInvalido`] para parâmetros
/// fora da faixa.
pub fn montar(
    chave: &str,
    conta: &str,
    grupo: i16,
    slot: i16,
    destino: i16,
    agora: i64,
) -> Result<String, ErroTroca> {
    if chave.is_empty() {
        return Err(ErroTroca::ChaveAusente);
    }
    if grupo < 0 || !(1..=MAX_CHANNEL).contains(&destino) || !(0..=3).contains(&slot) {
        return Err(ErroTroca::FormatoInvalido);
    }
    let expira = agora
        .checked_add(VALIDADE_SEGUNDOS)
        .filter(|valor| *valor >= 0 && *valor <= i64::from(u32::MAX))
        .ok_or(ErroTroca::FormatoInvalido)?;
    let exp_hi = u16::try_from(expira >> 16).map_err(|_| ErroTroca::FormatoInvalido)?;
    let exp_lo = u16::try_from(expira & 0xffff).map_err(|_| ErroTroca::FormatoInvalido)?;
    let mac = assinatura(chave, conta, grupo, slot, destino, expira)?;
    Ok(format!(
        "{PREFIXO}{destino} {destino} {slot} {exp_hi} {exp_lo} {} {} {} {} {slot}",
        mac[0], mac[1], mac[2], mac[3]
    ))
}

/// Verifica o token para a conta, grupo e canal de destino no instante `agora`.
///
/// # Errors
///
/// [`ErroTroca`] conforme o primeiro motivo de recusa (chave, formato,
/// assinatura, expiração, canal ou slot).
pub fn verificar(
    chave: &str,
    conta: &str,
    grupo: i16,
    canal_destino: i16,
    token: &str,
    agora: i64,
) -> Result<Claims, ErroTroca> {
    if chave.is_empty() {
        return Err(ErroTroca::ChaveAusente);
    }
    let lido = ler_token(token)?;
    if lido.destino != canal_destino {
        return Err(ErroTroca::CanalDivergente);
    }
    if !(0..=3).contains(&lido.slot) {
        return Err(ErroTroca::SlotInvalido);
    }
    let esperado = assinatura(chave, conta, grupo, lido.slot, lido.destino, lido.expira_em)?;
    let mut diferenca = 0u16;
    for (recebido, calculado) in lido.mac.iter().zip(esperado.iter()) {
        diferenca |= recebido ^ calculado;
    }
    if diferenca != 0 {
        return Err(ErroTroca::AssinaturaInvalida);
    }
    if agora >= lido.expira_em {
        return Err(ErroTroca::Expirado);
    }
    Ok(Claims {
        grupo,
        canal: lido.destino,
        slot: lido.slot,
        expira_em: lido.expira_em,
    })
}

/// Lê o token do campo `zero` do `_MSG_AccountLogin` (52 B com padding `NUL`).
#[must_use]
pub fn token_no_campo_zero(zero: &[u8; TAMANHO_TOKEN]) -> EntradaDeToken<'_> {
    let fim = zero
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(zero.len());
    let bytes = zero[..fim].trim_ascii();
    if bytes.first() != Some(&b'*') {
        return EntradaDeToken::SemToken;
    }
    match std::str::from_utf8(bytes) {
        Ok(token) => EntradaDeToken::Token(token),
        Err(_) => EntradaDeToken::FormatoInvalido,
    }
}

/// Interpreta nome e texto do sussurro como `/srv <canal>`.
#[must_use]
pub fn interpretar_srv(nome: &[u8], texto: &[u8], canal_atual: i16) -> ComandoSrv {
    let nome = nome.trim_ascii();
    let nome = nome.strip_prefix(b"/").unwrap_or(nome);
    if !nome.eq_ignore_ascii_case(b"srv") {
        return ComandoSrv::Ignorar;
    }
    let texto = texto.trim_ascii();
    if texto.is_empty() || !texto.iter().all(u8::is_ascii_digit) {
        return ComandoSrv::AlvoInvalido;
    }
    let Ok(digitos) = std::str::from_utf8(texto) else {
        return ComandoSrv::AlvoInvalido;
    };
    let Ok(alvo) = digitos.parse::<i16>() else {
        return ComandoSrv::AlvoInvalido;
    };
    if !(1..=MAX_CHANNEL).contains(&alvo) {
        return ComandoSrv::AlvoInvalido;
    }
    if alvo == canal_atual {
        return ComandoSrv::MesmoCanal;
    }
    ComandoSrv::Destino(alvo)
}

/// Digest SHA-256 do token para marcar uso único sem guardar o texto.
#[must_use]
pub fn digest(token: &str) -> [u8; 32] {
    Sha256::digest(token.as_bytes()).into()
}

#[cfg(test)]
mod testes;
