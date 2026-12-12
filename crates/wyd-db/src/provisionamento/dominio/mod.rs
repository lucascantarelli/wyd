//! Modelo puro do provisionamento: estado desejado, observado e plano.

pub mod observado;
pub mod plano;
pub mod papeis;

pub use observado::ObservedRole;
pub use plano::{plan, Drift, Plan, Step};
pub use papeis::{memberships, render, RoleSpec, MIGRATOR, OWNER, ROLES};
