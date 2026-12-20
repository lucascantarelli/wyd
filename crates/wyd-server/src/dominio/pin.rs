//! Regras puras da senha numérica (PIN) do CPSock.
//!
//! O PIN vivo fica no fio em `numeric_token[6]` (até 6 bytes, terminado em NUL). A
//! política aceita de 4 a 6 dígitos ASCII; a captura real do fluxo de troca do
//! cliente 7662 (2026-12-20) mandou o PIN atual e o novo com padding NUL, mas a
//! tolerância histórica ao prefixo duplicado (`864286` → `8642`) é mantida.

use std::fmt;

/// Mínimo de dígitos aceito no PIN.
pub const MIN_DIGITOS: usize = 4;
/// Máximo de dígitos aceito no PIN (tamanho do campo do fio).
pub const MAX_DIGITOS: usize = 6;
/// Falhas erradas antes do bloqueio temporário.
pub const MAX_FALHAS: u8 = 5;
/// Duração do bloqueio por falhas de PIN, em segundos.
pub const BLOQUEIO_SEGUNDOS: u64 = 600;

/// Recusa da etapa de PIN.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroPin {
    /// Fora da política (não numérico ou fora de 4..=6 dígitos).
    Formato,
    /// PIN não confere com o hash da conta.
    Incorreto,
    /// Conta bloqueada por excesso de tentativas.
    Bloqueado,
    /// `change_numeric=1` enviado sem o `change_numeric=0` aceito nesta conexão.
    TrocaNaoArmada,
}

impl ErroPin {
    /// Rótulo estável para log e diagnóstico (nunca carrega dígitos).
    #[must_use]
    pub fn como_str(self) -> &'static str {
        match self {
            Self::Formato => "pin_formato",
            Self::Incorreto => "pin_incorreto",
            Self::Bloqueado => "pin_bloqueado",
            Self::TrocaNaoArmada => "troca_nao_armada",
        }
    }
}

impl fmt::Display for ErroPin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Formato => write!(f, "PIN fora da política de 4 a 6 dígitos"),
            Self::Incorreto => write!(f, "PIN incorreto"),
            Self::Bloqueado => write!(f, "PIN bloqueado por excesso de tentativas"),
            Self::TrocaNaoArmada => write!(f, "troca de PIN sem o PIN atual aceito"),
        }
    }
}

impl std::error::Error for ErroPin {}

/// Resultado de um PIN aceito pela fonte de contas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultadoPin {
    /// O PIN informado confere com o hash cadastrado.
    Conferido,
    /// Primeira entrada: o PIN informado foi cadastrado.
    Cadastrado,
    /// O PIN novo substituiu o hash anterior.
    Alterado,
}

impl ResultadoPin {
    /// Rótulo estável para log (nunca carrega dígitos).
    #[must_use]
    pub fn como_str(self) -> &'static str {
        match self {
            Self::Conferido => "conferido",
            Self::Cadastrado => "cadastrado",
            Self::Alterado => "alterado",
        }
    }
}

fn sem_nulos(entrada: &[u8]) -> &[u8] {
    let fim = entrada
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(entrada.len());
    &entrada[..fim]
}

/// Normaliza o PIN do fio: remove o padding NUL e exige 4..=6 dígitos ASCII.
///
/// # Errors
///
/// [`ErroPin::Formato`] quando o tamanho ou os bytes não respeitam a política.
pub fn normalizar(entrada: &[u8]) -> Result<String, ErroPin> {
    let bytes = sem_nulos(entrada);
    if !(MIN_DIGITOS..=MAX_DIGITOS).contains(&bytes.len()) || !bytes.iter().all(u8::is_ascii_digit)
    {
        return Err(ErroPin::Formato);
    }
    String::from_utf8(bytes.to_vec()).map_err(|_| ErroPin::Formato)
}

/// Candidatos a PIN para o valor do fio, do mais longo para o mais curto.
///
/// O primeiro é sempre o valor inteiro. Com 6 posições, o cliente pode ter
/// duplicado um PIN de 4 ou 5 dígitos no campo; o prefixo só entra se a cauda
/// repetir o começo. O último candidato é o valor digitado de verdade para o
/// primeiro cadastro.
///
/// # Errors
///
/// [`ErroPin::Formato`] quando o valor do fio está fora da política.
pub fn candidatos(entrada: &[u8]) -> Result<Vec<String>, ErroPin> {
    let pin = normalizar(entrada)?;
    let mut lista = vec![pin.clone()];
    if pin.len() == MAX_DIGITOS {
        for tamanho in (MIN_DIGITOS..MAX_DIGITOS).rev() {
            if pin[tamanho..] == pin[..MAX_DIGITOS - tamanho] {
                lista.push(pin[..tamanho].to_string());
            }
        }
    }
    Ok(lista)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn normaliza_pin_com_padding_e_recusa_formato_invalido() {
        assert_eq!(normalizar(b"1234\0\0"), Ok("1234".into()));
        assert_eq!(normalizar(b"123456"), Ok("123456".into()));
        assert_eq!(normalizar(b"123\0\0\0"), Err(ErroPin::Formato));
        assert_eq!(normalizar(b"12a4\0\0"), Err(ErroPin::Formato));
        assert_eq!(normalizar(b"\0\0\0\0\0\0"), Err(ErroPin::Formato));
    }

    #[test]
    fn candidatos_aceitam_prefixo_duplicado_so_quando_a_cauda_repete() {
        assert_eq!(candidatos(b"8642\0\0"), Ok(vec!["8642".into()]));
        assert_eq!(
            candidatos(b"864286"),
            Ok(vec!["864286".into(), "8642".into()])
        );
        assert_eq!(
            candidatos(b"123451"),
            Ok(vec!["123451".into(), "12345".into()])
        );
        assert_eq!(
            candidatos(b"432143"),
            Ok(vec!["432143".into(), "4321".into()])
        );
        assert_eq!(candidatos(b"123456"), Ok(vec!["123456".into()]));
        assert_eq!(candidatos(b"654321"), Ok(vec!["654321".into()]));
        assert_eq!(candidatos(b"12"), Err(ErroPin::Formato));
    }
}
