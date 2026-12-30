//! Consumo e criação gravados pelo fluxo Mortal→Arch.
//!
//! Ficam separados de `dominio::arch` para respeitar o teto de 300 linhas por
//! módulo e são reexportados por `dominio::arch`.

use crate::dominio::arch::LugarDoItemArch;
use crate::modelo::id::CharacterId;
use crate::modelo::personagem::ItemResumo;

/// Consumo efetivado na transação e o estado gravado no slot depois dele.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsumoDeArch {
    /// Lugar de origem do item.
    pub lugar: LugarDoItemArch,
    /// Slot local no lugar de origem.
    pub slot: u8,
    /// Item que ocupava o slot antes do consumo.
    pub esperado: ItemResumo,
    /// Item que ficou gravado no slot; `None` quando o slot ficou vazio.
    pub resultado: Option<ItemResumo>,
}

/// Resultado gravado da criação do Arch: identificador e consumo real.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CriacaoDeArchGravada {
    /// Identificador do Arch criado.
    pub arch_id: CharacterId,
    /// Consumo efetivado na mesma transação da criação.
    pub consumo: Vec<ConsumoDeArch>,
}
