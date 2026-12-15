//! Modelo da configuração do jogo (`Config.bin`) — 30 bytes, 14 posições `i16`.
//!
//! O cliente lê `Config.bin` na própria pasta como uma struct de 30 bytes,
//! `struct SaveUpdatAndConfig { short Version; short Config[14]; }`: 2 bytes de versão
//! seguidos de 14 posições `i16`. O layout foi lido do código do cliente de referência
//! (`NewApp::Initialize`, `Projects/TMProject/NewApp.h`) e conferido contra o arquivo real
//! do cliente 7662 que está em `wyd-client/files/client/Config.bin` (`V`, 2026-12-04:
//! `Version = 7649`, `Config = [7, 2, 20, 20, -1, 49, 2, 1, 1, 1, 0, 0, 0, 1]`).
//!
//! Posições conhecidas — faixa que o launcher oferece e o que o cliente faz com o valor, com o
//! endereço em `WYD.exe` (`V`, desmontado em 2026-12-05):
//!
//! | Posição | Campo | Faixa do launcher | O que o cliente faz |
//! |---:|---|---|---|
//! | 0 | modo de vídeo | 1..=11 | índice da tabela [`MODOS`], aplicado em `0x54a59e`–`0x54a616`; se o modo não existe no sistema, volta ao padrão (`0x54a61f`) |
//! | 1 | suavização da malha | 0..=2 | vai para `0x616d18`; 3 ou mais cai para 2 (`0x54a30b`) e depois é **forçado em 1** (`0x54a522`) — não é opção |
//! | 2 | som dos efeitos | 0..=100 | aplicado em `+0x184` do objeto de som (`0x54a365`), **sem recorte** |
//! | 3 | música | 0..=100 | aplicado em `+0x188` (`0x54a378`), **sem recorte** |
//! | 4 | reservado | — | copiado e não usado (`0x54a38b`); preservado (`-1` no cliente real) |
//! | 5 | brilho | 0..=100 | recortado para 0..100 (`0x54a4e2`–`0x54a50e`) e usado no render |
//! | 6 | cursor | 1..=2 | `1` vira cursor do sistema; qualquer outro vira cursor do jogo (`0x54a52c`) |
//! | 7 | demo | 0..=1 | `ds:0x622c00` (`0x54a3b2`); não é escolha do jogador |
//! | 8 | janela | 0..=1 | **`0` = tela cheia, `≠0` = janela**: `sete` sobre `== 0` (`0x54a3dd`) escolhe `WS_POPUP` (`0x54a7a9`) ou a janela com moldura (`0x54a7b5`) |
//! | 9 | interface | 0..=2 | **forçado em 2** (`0x54a4af`) — não é opção |
//! | 10 | câmera giratória | 0..=1 | maior que 0 vira 1 (`0x54a43d`) |
//! | 11 | DXT | 0..=1 | `0` **liga** (`sete` em `0x54a4b9` → `ds:0x6103fc`) |
//! | 12 | teclado | 0..=2 | `ds:0x277c068` (`0x54a473`) |
//! | 13 | câmera | 0..=2 | **forçado em 1** (`0x54a4a5`) — não é opção |
//!
//! A faixa é a do **setter** — o que a janela oferece. Na **leitura** não há recorte: o cliente
//! aplica o `i16` que veio, e recusar o arquivo por causa de um valor fora dessa faixa jogaria
//! fora a configuração do jogador. [`ConfigJogo::parse`] só confere o tamanho.
//!
//! Regras do modelo:
//!
//! 1. **Nada é adivinhado.** Arquivo com tamanho diferente de 30 bytes (ou 30 + 2 de
//!    trailer legado) é recusado; o que está dentro é lido e devolvido byte a byte.
//! 2. **Fora da faixa não grava.** Cada `definir_*` valida antes de mudar; configurar valor
//!    que o cliente recortaria silenciosamente é [`ConfigError::Valor`]. O valor que já estava
//!    no arquivo não passa por essa checagem: só quem chama um `definir_*` é cobrado.
//!
//! O codec binário fica em [`crate::adaptador::formato::configuracao`] e a leitura/gravação
//! atômica com backup em [`crate::aplicacao::preparar_configuracao`]; este módulo não chama
//! `std::fs`.

mod erro;
mod jogo;
mod modos;
#[cfg(test)]
mod tests;

pub use erro::ConfigError;
pub use jogo::ConfigJogo;
pub use modos::{ModoVideo, MODOS};
#[cfg(test)]
pub(crate) use tests::REAL;

/// Tamanho da struct `SaveUpdatAndConfig` (2 + 14 * 2).
pub const TAMANHO: usize = 30;

/// Tamanho aceito do arquivo quando o cliente oficial anexa o trailer de 2 bytes.
pub(crate) const TAMANHO_COM_TRAILER: usize = 32;

/// Versão escrita quando o arquivo não existe: a do `Config.bin` do cliente 7662 medido
/// (`V`, 2026-12-04). O fallback interno do cliente usa 7000 (`0x54a22b`), que é o estado
/// "arquivo ausente"; o launcher grava a versão do cliente instalado, não a do fallback.
pub const VERSAO_PADRAO: i16 = 7649;

/// Defaults do cliente quando `Config.bin` não existe: o bloco que `WYD.exe` grava em
/// `0x54a22b`–`0x54a2b2` (`V`, 2026-12-05), com som e música em 100 e brilho 57.
const PADRAO: [i16; 14] = [7, 2, 100, 100, -1, 57, 2, 1, 1, 1, 0, 0, 0, 1];
