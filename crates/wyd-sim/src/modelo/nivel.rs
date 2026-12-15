//! Estado de nível e experiência (`S2`).

/// Nível e EXP dentro dele.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LevelState {
    /// Nível atual.
    pub level: u16,
    /// EXP acumulada dentro do nível.
    pub exp_into_level: u64,
}
