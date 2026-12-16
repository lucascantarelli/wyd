//! Corpos testáveis dos comandos da janela, sem `tauri::State`.
//!
//! Cada comando tem um arquivo próprio e chama a API fina do núcleo; a borda Tauri fica em
//! `adaptador::tauri` e a composição em `main.rs`.

pub mod abrir_jogo;
pub mod atualizar;
pub mod configurar;
pub mod escolher_pasta;
pub mod verificar;
