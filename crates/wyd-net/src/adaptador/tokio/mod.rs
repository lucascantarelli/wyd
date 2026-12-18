//! Adaptador Tokio do `wyd-net` (`N4`): TCP, tarefas, timeouts e relógio real.
//!
//! O driver implementa [`crate::porta::transporte::Transporte`] e
//! [`crate::porta::relogio::Relogio`] sem decidir identidade, sessão ou limite: os tetos,
//! a taxa e os prazos continuam vindos de [`crate::modelo::perfil::PerfilDeRede`] e são
//! aplicados pela `aplicacao` de `N3`. A fachada síncrona [`ConexaoDeRede`] existe para
//! chamadores bloqueantes (como o listener CPSock do `wyd-server`) usarem a mesma sessão
//! de rede sem duplicar regra de negócio.

pub mod cliente;
pub mod conexao;
pub mod relogio;
pub mod servidor;
pub mod sonda;

pub use cliente::{conectar, conectar_com_prazo};
pub use conexao::{ConexaoDeRede, EscritorTokio, RuntimeTokio};
pub use relogio::RelogioTokio;
pub use servidor::{ConexaoTokio, ListenerTokio};
pub use sonda::{sondar, sondar_caminho, status_ok};
