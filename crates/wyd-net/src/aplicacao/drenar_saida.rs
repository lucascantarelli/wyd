//! Drenagem da fila de saída sobre a porta de transporte (`N3`).
//!
//! A fila ([`FilaSaida`]) guarda a política de pressão; este caso de uso aplica a
//! política ao transporte: enfileira, drena até a quantidade pedida e escreve em ordem.
//! Overflow vira [`Erro::FilaCheia`] sem espera.

use std::time::Duration;

use crate::dominio::pressao::FilaSaida;
use crate::error::Erro;
use crate::porta::metricas::Metricas;
use crate::porta::transporte::Transporte;

/// Enfileira um quadro e drena a fila imediatamente para o transporte usando `prazo`.
pub async fn enviar<T: Transporte>(
    transporte: &mut T,
    fila: &FilaSaida,
    dados: &[u8],
    metricas: &dyn Metricas,
    prazo: Duration,
) -> Result<(), Erro> {
    fila.enviar()?;
    drenar(transporte, fila, &[dados], metricas, prazo).await?;
    Ok(())
}

/// Drena até `pendentes.len()` itens e escreve cada um em ordem com `prazo`.
///
/// Devolve quantos itens saíram; `0` quando a fila está vazia.
pub async fn drenar<T: Transporte>(
    transporte: &mut T,
    fila: &FilaSaida,
    pendentes: &[&[u8]],
    metricas: &dyn Metricas,
    prazo: Duration,
) -> Result<usize, Erro> {
    let quantidade = fila.drenar(pendentes.len());
    for item in &pendentes[..quantidade] {
        transporte.escrever_com_timeout(item, prazo).await?;
        metricas.bytes_saida(item.len() as u64);
    }
    Ok(quantidade)
}
