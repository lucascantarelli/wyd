//! Papel de um token de serviço e a hierarquia entre papéis.
//!
//! Regra pura, sem I/O: o adaptador de autenticação classifica o token e esta
//! hierarquia decide se o papel atende ao mínimo da rota.

/// Papel mínimo de um token de serviço.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Papel {
    /// Acesso administrativo pleno.
    Admin,
    /// Moderação de conta, kick e broadcast (`RN-ADM-001`).
    Moderator,
    /// Acesso de membro (insuficiente para rotas administrativas).
    Member,
}

/// Alias em inglês para [`Papel`].
pub type Role = Papel;

/// Verdadeiro quando `papel` atende ao mínimo `minimo`.
#[must_use]
pub fn tem_papel_minimo(papel: Papel, minimo: Papel) -> bool {
    matches!(
        (papel, minimo),
        (Papel::Admin, _)
            | (Papel::Moderator, Papel::Moderator | Papel::Member)
            | (Papel::Member, Papel::Member)
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn admin_atende_a_qualquer_minimo() {
        for minimo in [Papel::Admin, Papel::Moderator, Papel::Member] {
            assert!(tem_papel_minimo(Papel::Admin, minimo));
        }
    }

    #[test]
    fn moderator_nao_atende_ao_minimo_admin() {
        assert!(!tem_papel_minimo(Papel::Moderator, Papel::Admin));
        assert!(tem_papel_minimo(Papel::Moderator, Papel::Moderator));
        assert!(tem_papel_minimo(Papel::Moderator, Papel::Member));
    }

    #[test]
    fn member_so_atende_ao_minimo_member() {
        assert!(tem_papel_minimo(Papel::Member, Papel::Member));
        assert!(!tem_papel_minimo(Papel::Member, Papel::Moderator));
        assert!(!tem_papel_minimo(Papel::Member, Papel::Admin));
    }
}
