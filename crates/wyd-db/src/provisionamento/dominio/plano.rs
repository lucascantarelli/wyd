//! Decisão entre o cluster observado e o estado desejado.

use std::collections::HashMap;

use super::observado::PapelObservado;
use super::papeis::EspecificacaoPapel;

/// Um passo que `apply` pode executar.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Etapa {
    /// Cria o papel com o atributo desejado.
    CreateRole {
        /// Nome do papel.
        name: &'static str,
        /// Atributo `LOGIN` desejado.
        login: bool,
    },
    /// Concede a membership direta que falta.
    GrantMembership {
        /// Papel dono.
        owner: &'static str,
        /// Papel membro.
        member: &'static str,
    },
}

/// Divergência que `apply` não corrige.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TipoDesvio {
    /// `LOGIN`/`NOLOGIN` diferente do desejado.
    Login {
        /// Atributo desejado.
        expected: bool,
        /// Atributo encontrado.
        found: bool,
    },
    /// Membership desejada que o `assert!` de `spec.rs` já impede; reservada ao `match`.
    MissingMembership {
        /// Papel dono ausente.
        owner: &'static str,
    },
}

/// Uma divergência de papel.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Desvio {
    /// Papel cujo estado diverge.
    pub role: &'static str,
    /// Tipo da divergência.
    pub kind: TipoDesvio,
}

impl Desvio {
    /// Monta o drift de `LOGIN`/`NOLOGIN`; usado pelo binário e pelos testes.
    #[must_use]
    pub fn login(role: &'static str, expected: bool, found: bool) -> Self {
        Self {
            role,
            kind: TipoDesvio::Login { expected, found },
        }
    }
}

/// O que fazer com o cluster observado.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plano {
    /// Passos executáveis: todas as criações antes dos grants.
    pub steps: Vec<Etapa>,
    /// Divergências que `apply` não corrige.
    pub drifts: Vec<Desvio>,
}

impl Plano {
    /// Monta um plano a partir das partes; usado por testes e pelo binário.
    #[must_use]
    pub fn new(steps: Vec<Etapa>, drifts: Vec<Desvio>) -> Self {
        Self { steps, drifts }
    }

    /// `true` quando não há passo a executar.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// `true` quando alguma divergência impede `apply`.
    #[must_use]
    pub fn has_drift(&self) -> bool {
        !self.drifts.is_empty()
    }
}

/// Compara o estado desejado com o observado. Papel extra é ignorado.
#[must_use]
pub fn plan(desired: &[EspecificacaoPapel], observed: &[PapelObservado]) -> Plano {
    let by_name: HashMap<&str, &PapelObservado> = observed
        .iter()
        .map(|role| (role.name.as_str(), role))
        .collect();
    let mut steps = Vec::new();
    let mut drifts = Vec::new();

    for expected in desired {
        match by_name.get(expected.name) {
            None => steps.push(Etapa::CreateRole {
                name: expected.name,
                login: expected.login,
            }),
            Some(found) => {
                if found.login != expected.login {
                    drifts.push(Desvio {
                        role: expected.name,
                        kind: TipoDesvio::Login {
                            expected: expected.login,
                            found: found.login,
                        },
                    });
                }
            }
        }
    }

    for expected in desired {
        let found = by_name
            .get(expected.name)
            .map(|role| role.member_of.as_slice());
        for owner in expected.member_of {
            let already_member =
                found.is_some_and(|members| members.iter().any(|name| name == owner));
            if !already_member {
                steps.push(Etapa::GrantMembership {
                    owner,
                    member: expected.name,
                });
            }
        }
    }

    Plano { steps, drifts }
}
