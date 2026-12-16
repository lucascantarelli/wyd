//! `wyd-launcher` — verificador do manifesto do patch.
//!
//! O manifesto é o do `ADR-LCH-0001`: JSON versionado com `schema`, `channel`, `version`,
//! `client_build`, `min_version` e `files[{path, size, sha256, url}]`. Este crate lê o
//! manifesto, recusa o que não é verificável e compara cada arquivo com o `sha256`
//! declarado antes de qualquer aplicação.
//!
//! O conteúdo do patch da `0.1.0` está fechado por `LCLI-02` (2026-11-25, opção A) e a
//! lista medida fica em `planejamento-0.1.0/wyd-client/registro-do-cliente.md` §5.1.
//!
//! A canonização RFC 8785 (`LLCH-01`) tem código em [`canon`] e a verificação da assinatura
//! Ed25519 destacada (`LLCH-03`) em [`signature`]. Assinar e publicar é da operação de release,
//! com a chave privada fora do repositório. A aplicação com rollback (`WYDLCH-F1`) está em
//! [`patch`]; baixar o manifesto continua fora do crate (porta [`Fonte`] para quem baixa).
//! Verificar hash detecta corrupção; a assinatura autentica a origem.
//!
//! O lado do jogador fica em dois módulos: [`config_jogo`] lê e grava o `Config.bin`
//! (resolução, som, música, brilho e efeitos) e [`jogo`] abre o `WYD.exe` com a pasta do
//! jogo como diretório de trabalho. A janela (`crates/wyd-launcher-ui`) chama a fronteira fina
//! [`api`].
//!
//! As camadas puras são [`modelo`], [`dominio`] e [`aplicacao`]; [`porta`] define os contratos de
//! saída e [`adaptador`] guarda HTTP, filesystem, processo, relógio e formatos binários. Os
//! módulos de topo continuam como fachadas com a API pública histórica. [`api`] é a fronteira
//! fina da janela (`wyd-launcher-ui`), com erro e progresso tipados.

#![deny(missing_docs)]

pub mod adaptador;
pub mod api;
pub mod aplicacao;
pub mod canon;
pub mod config_jogo;
pub mod dominio;
pub mod http;
pub mod jogo;
pub mod manifest;
pub mod modelo;
pub mod patch;
pub mod porta;
pub mod serverlist;
pub mod signature;
pub mod verify;
pub mod wyt;

pub use canon::{canonicalize, canonicalize_str, CanonError};
pub use config_jogo::{ConfigJogo, Gravacao, ModoVideo};
pub use http::{FonteHttp, HttpError, Progresso as ProgressoDownload};
pub use jogo::{Aberto, JogoError, Plano};
pub use manifest::{FileEntry, Manifest, ManifestError};
pub use patch::{aplicar, Aplicado, Fonte, FonteDeDiretorio, PatchError};
pub use serverlist::{
    build, build_sn, canais_do_grid, channel_row_count, decode, filled, parse_sn, validar_canal,
    CanalJogo, Entrada, ListaError, ServerlistError, SnInfo,
};
pub use signature::{
    hex_fixo, hexadecimal, ler_chave, ler_chaves, verificar, PublicKey, SignatureError, TrustStore,
};
pub use verify::{sha256_hex, verify, Divergence, Report};
pub use wyt::{decode as decode_wyt, Wyt, WytError};
