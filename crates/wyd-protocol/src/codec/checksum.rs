//! Política de checksum do CPSock: soma (claro × cifrado) + decisão.
//!
//! O checksum é `soma(cifrado) - soma(claro)` com wrap de 8 bits, calculado por
//! [`decode_in_place`](super::ofuscacao::decode_in_place). O legado **tolerava**
//! divergência (`CPSock.cpp:457-466`); a decisão da stack nova está registrada em
//! `planejamento-0.1.0/wyd-protocol/lacunas.md` (`LPRT-02`): entrada de rede usa
//! [`ChecksumPolicy::Strict`], captura e diagnóstico usam [`ChecksumPolicy::Tolerant`].

use super::ofuscacao::TransformError;

/// Política de verificação do checksum declarado no `HEADER`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChecksumPolicy {
    /// Divergência é erro tipado (entrada de rede do servidor).
    #[default]
    Strict,
    /// Divergência só é observável (captura, diagnóstico, RE).
    Tolerant,
}

/// Resultado observável de um checksum, independente da política.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChecksumOutcome {
    /// Os dois valores conferem.
    Match,
    /// Os valores divergem; `Tolerant` devolve este resultado em vez de erro.
    Mismatch {
        /// Checksum calculado sobre o frame.
        computed: u8,
        /// Checksum declarado no cabeçalho.
        declared: u8,
    },
}

/// Confere o checksum e preserva a divergência no resultado.
///
/// `Strict` transforma `Mismatch` em [`TransformError::ChecksumMismatch`];
/// `Tolerant` devolve `Mismatch` para diagnóstico e captura.
pub fn check(
    computed: u8,
    declared: u8,
    policy: ChecksumPolicy,
) -> Result<ChecksumOutcome, TransformError> {
    let outcome = if computed == declared {
        ChecksumOutcome::Match
    } else {
        ChecksumOutcome::Mismatch { computed, declared }
    };
    match (policy, outcome) {
        (ChecksumPolicy::Strict, ChecksumOutcome::Mismatch { computed, declared }) => {
            Err(TransformError::ChecksumMismatch { computed, declared })
        }
        _ => Ok(outcome),
    }
}

/// Verifica o checksum calculado contra o declarado, conforme a política.
pub fn verify(computed: u8, declared: u8, policy: ChecksumPolicy) -> Result<(), TransformError> {
    check(computed, declared, policy).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_rejects_mismatch_and_tolerant_lets_it_pass() {
        assert_eq!(verify(0xAB, 0xAB, ChecksumPolicy::Strict), Ok(()));
        assert_eq!(
            verify(0xAB, 0xAC, ChecksumPolicy::Strict),
            Err(TransformError::ChecksumMismatch {
                computed: 0xAB,
                declared: 0xAC
            })
        );
        assert_eq!(verify(0xAB, 0xAC, ChecksumPolicy::Tolerant), Ok(()));
    }

    #[test]
    fn detailed_check_preserves_mismatch_for_tolerant_policy() {
        assert_eq!(
            check(0xAB, 0xAB, ChecksumPolicy::Strict),
            Ok(ChecksumOutcome::Match)
        );
        assert_eq!(
            check(0xAB, 0xAC, ChecksumPolicy::Strict),
            Err(TransformError::ChecksumMismatch {
                computed: 0xAB,
                declared: 0xAC
            })
        );
        assert_eq!(
            check(0xAB, 0xAC, ChecksumPolicy::Tolerant),
            Ok(ChecksumOutcome::Mismatch {
                computed: 0xAB,
                declared: 0xAC
            })
        );
    }
}
