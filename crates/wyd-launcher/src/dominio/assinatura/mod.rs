//! Verificação da assinatura Ed25519 destacada (`LLCH-03`, `ADR-LCH-0001` §3).
//!
//! A assinatura cobre os **bytes canônicos** do manifesto (RFC 8785, ver
//! [`crate::dominio::canonizacao`]) e vive no arquivo irmão `manifest.json.sig`. Este módulo é o
//! **único dono do formato**: verifica ([`TrustStore::verify`]) e fornece o hexadecimal e o parser
//! de chave que o assinador de release (`crates/wyd-launcher/src/bin/wyd-manifest-sign.rs`) usa
//! para gravar. Assinante e verificador compartilham o código, então não podem divergir nem na
//! canonização nem no encoding.
//!
//! **Encoding fixado aqui** (o ADR deixou para a primeira implementação): `manifest.json.sig` guarda
//! os 64 bytes da assinatura em **hexadecimal minúsculo** (128 caracteres), com espaço ou quebra de
//! linha nas pontas tolerados e nada mais. A chave pública embutida no launcher usa a mesma forma,
//! 64 caracteres hexadecimais minúsculos para 32 bytes. Forma diferente é recusada, não adivinhada.
//!
//! A chave pública pode ser **lista** (`key_id=hex,key_id=hex`): é o que permite rotação com
//! sobreposição — o executável publicado na troca aceita o manifesto assinado pela chave antiga e o
//! assinado pela nova, sem bloquear quem ainda não atualizou. Procedimento em
//! `planejamento-0.1.0/wyd-launcher/docs/specs/manifesto-e-patch.md` §3.2.

mod chaves;
#[cfg(test)]
mod tests;
mod verificacao;

pub use chaves::{ler_chave, ler_chaves, PublicKey, TrustStore};
pub use verificacao::{hex_fixo, hexadecimal, verificar, SignatureError};
