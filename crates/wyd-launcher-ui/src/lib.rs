//! Superfície testável da janela do launcher, sem WebView.
//!
//! A composição Tauri fica em `main.rs`; aqui vive o que pode ser exercitado no Linux e no
//! Windows sem abrir janela: o estado exibido, a mensagem de erro, os corpos dos cinco
//! comandos que chamam `wyd_launcher::api` e os adaptadores de caminho/arquivo e da borda
//! Tauri. A `U1` criou esta fronteira, a `U2` trouxe estado e erro explícitos e a `U3`
//! dividiu os comandos em um arquivo por comando.

#![deny(missing_docs)]

use wyd_launcher::api::Api;

pub mod adaptador;
pub mod comandos;
pub mod erro;
pub mod estado;

/// Instância local da API fina com as chaves embutidas em compile-time.
#[must_use]
pub fn api_local() -> Api {
    Api::local_com_chaves_publicas(option_env!("WYD_MANIFEST_PUBLIC_KEY"))
}
