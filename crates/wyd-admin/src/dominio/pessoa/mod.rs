//! Pessoa do portal: sessão revogável e o token que ela identifica.
//!
//! Regra pura: reconhece a forma do hash do `jti`, do instante e do agente, e recusa o que não
//! pode virar linha em `portal.person_session`. Quem grava é o portão de banco.

pub mod sessao;
