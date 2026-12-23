//! Regras puras dos deltas de visibilidade de cena no passo e no teleporte.
//!
//! A referência OpenWYD (`GridMulticast`, `ViewRange = 16` em `Basedef.h`) compara a janela
//! de visão da origem e a do destino, em Chebyshev, para decidir o que cada observador em
//! cena recebe: o quadro de ação, `RemoveMob` ao sair da vista ou `CreateMob` ao entrar.
//! [`delta_de_visibilidade`] é a única classificação desse delta; a borda
//! (`visibilidade::multicast::mover`) calcula os dois estados, aplica a classificação, reconcilia
//! `visiveis` e a posição sob o lock e enfileira os quadros (segurando os do próprio movente atrás
//! de um portão); depois escreve a resposta ao movente fora do lock, libera o portão e espera a
//! confirmação dos quadros próprios.

use wyd_core::modelo::posicao::Ponto;

/// Raio de visão em células do grid (`VIEWGRIDX = 33`, metade 16; `Basedef.h`).
pub const RAIO_DE_VISAO: u32 = 16;

/// Delta de visibilidade que um observador em cena recebe de quem se moveu no passo ou no
/// teleporte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeltaDeVisibilidade {
    /// O observador está fora das duas janelas de visão.
    Nenhum,
    /// O observador permanece na vista: recebe só o quadro de ação (`GridMulticast`).
    Acao,
    /// O observador perdeu a vista: recebe a ação e depois `RemoveMob`.
    AcaoERemover,
    /// O observador ganhou a vista: recebe `CreateMob` e depois a ação.
    CriarEAcao,
}

/// `true` quando `observador` está na janela de visão centrada em `centro` (Chebyshev ≤ 16).
#[must_use]
pub fn na_vista(centro: Ponto, observador: Ponto) -> bool {
    centro.x.abs_diff(observador.x) <= RAIO_DE_VISAO
        && centro.y.abs_diff(observador.y) <= RAIO_DE_VISAO
}

/// Classifica o delta de um observador pelos estados de visibilidade antes e depois do salto.
///
/// `visivel_antes` é a visibilidade efetiva do observador para quem se move antes do salto;
/// `visivel_depois` é a visibilidade do destino. A combinação decide quais quadros o
/// observador recebe.
#[must_use]
pub fn delta_de_visibilidade(visivel_antes: bool, visivel_depois: bool) -> DeltaDeVisibilidade {
    match (visivel_antes, visivel_depois) {
        (true, true) => DeltaDeVisibilidade::Acao,
        (true, false) => DeltaDeVisibilidade::AcaoERemover,
        (false, true) => DeltaDeVisibilidade::CriarEAcao,
        (false, false) => DeltaDeVisibilidade::Nenhum,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn janela_de_visao_usa_chebyshev_de_raio_16() {
        let centro = Ponto::novo(100, 100);
        assert!(na_vista(centro, Ponto::novo(116, 116)));
        assert!(na_vista(centro, Ponto::novo(84, 84)));
        assert!(!na_vista(centro, Ponto::novo(117, 100)));
        assert!(!na_vista(centro, Ponto::novo(100, 83)));
    }

    #[test]
    fn salto_classifica_acao_remocao_criacao_e_ausencia() {
        assert_eq!(delta_de_visibilidade(true, true), DeltaDeVisibilidade::Acao);
        assert_eq!(
            delta_de_visibilidade(true, false),
            DeltaDeVisibilidade::AcaoERemover
        );
        assert_eq!(
            delta_de_visibilidade(false, true),
            DeltaDeVisibilidade::CriarEAcao
        );
        assert_eq!(
            delta_de_visibilidade(false, false),
            DeltaDeVisibilidade::Nenhum
        );
    }
}
