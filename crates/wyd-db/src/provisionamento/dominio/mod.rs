//! Modelo puro do provisionamento: estado desejado, observado e plano.

pub mod observado;
pub mod papeis;
pub mod plano;

pub use observado::ObservedRole;
pub use papeis::{memberships, render, RoleSpec, MIGRATOR, OWNER, ROLES};
pub use plano::{plan, Drift, Plan, Step};
