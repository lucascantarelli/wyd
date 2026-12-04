//! Validação de quadro local (`RF-NET-005`).
//!
//! O layout real do fio é do `wyd-protocol` e continua bloqueado por `LPRT-03`. Este
//! módulo define apenas o **harness** de tamanho: cabeçalho de 4 bytes big-endian com o
//! tamanho do corpo, mais um byte de tipo. Nenhum offset é exportado como protocolo.
//!
//! Um quadro acima do teto ou truncado é descartado; o log leva motivo e tamanho, nunca
//! o corpo.

use crate::error::Erro;

/// Maior corpo de quadro aceito pelo harness.
pub const MAX_QUADRO: usize = 60 * 1024;

/// Quadro validado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quadro<'a> {
    /// Tipo local do harness.
    pub tipo: u8,
    /// Corpo.
    pub corpo: &'a [u8],
}

/// Monta um quadro do harness, recusando corpo acima do teto.
pub fn enquadrar(tipo: u8, corpo: &[u8]) -> Result<Vec<u8>, Erro> {
    if corpo.len() > MAX_QUADRO {
        return Err(Erro::AcimaDoLimite {
            recebido: corpo.len(),
            maximo: MAX_QUADRO,
        });
    }
    let mut saida = Vec::with_capacity(5 + corpo.len());
    saida.extend_from_slice(&(corpo.len() as u32).to_be_bytes());
    saida.push(tipo);
    saida.extend_from_slice(corpo);
    Ok(saida)
}

/// Lê um quadro do início do buffer e devolve o restante.
///
/// Cabeçalho incompleto, tamanho acima do teto ou buffer truncado são
/// [`Erro::PacoteMalformado`]; o chamador decide fechar ou descartar.
pub fn ler_quadro(buffer: &[u8]) -> Result<(Quadro<'_>, &[u8]), Erro> {
    if buffer.len() < 5 {
        return Err(Erro::PacoteMalformado {
            motivo: "cabecalho_incompleto",
        });
    }
    let tamanho = u32::from_be_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]) as usize;
    if tamanho > MAX_QUADRO {
        return Err(Erro::PacoteMalformado {
            motivo: "corpo_acima_do_teto",
        });
    }
    let fim = 5 + tamanho;
    if buffer.len() < fim {
        return Err(Erro::PacoteMalformado {
            motivo: "corpo_truncado",
        });
    }
    Ok((
        Quadro {
            tipo: buffer[4],
            corpo: &buffer[5..fim],
        },
        &buffer[fim..],
    ))
}

/// Linha de log de descarte, sem corpo nem offset.
#[must_use]
pub fn log_descarte(erro: &Erro, recebido: usize) -> String {
    let motivo = match erro {
        Erro::PacoteMalformado { motivo } => *motivo,
        Erro::AcimaDoLimite { .. } => "acima_do_limite",
        _ => "desconhecido",
    };
    format!("event=frame_descartado motivo={motivo} bytes={recebido}")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ida_e_volta_preserva_tipo_e_corpo() {
        let bytes = enquadrar(7, b"abc").unwrap();
        let (quadro, resto) = ler_quadro(&bytes).unwrap();
        assert_eq!(quadro.tipo, 7);
        assert_eq!(quadro.corpo, b"abc");
        assert!(resto.is_empty());
    }

    #[test]
    fn truncado_e_acima_do_teto_sao_malformados() {
        assert!(matches!(
            ler_quadro(&[0, 0, 0]),
            Err(Erro::PacoteMalformado {
                motivo: "cabecalho_incompleto"
            })
        ));
        let mut grande = ((MAX_QUADRO as u32) + 1).to_be_bytes().to_vec();
        grande.push(1);
        assert!(matches!(
            ler_quadro(&grande),
            Err(Erro::PacoteMalformado {
                motivo: "corpo_acima_do_teto"
            })
        ));
        let truncado = enquadrar(1, b"abc").unwrap()[..6].to_vec();
        assert!(matches!(
            ler_quadro(&truncado),
            Err(Erro::PacoteMalformado {
                motivo: "corpo_truncado"
            })
        ));
    }

    #[test]
    fn log_nao_ecoa_corpo() {
        let erro = Erro::PacoteMalformado {
            motivo: "corpo_truncado",
        };
        let linha = log_descarte(&erro, 9);
        assert!(linha.contains("motivo=corpo_truncado"));
        assert!(!linha.contains("segredo"));
    }
}
