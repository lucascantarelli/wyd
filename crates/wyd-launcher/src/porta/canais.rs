//! Porta de leitura da lista de canais publicada pelo portal.
//!
//! O launcher não fala SQL: consulta a rota pública `/api/canais` do portal e recebe apenas
//! o JSON com os canais habilitados. O adaptador HTTP implementa esta porta; os casos de uso
//! recebem o texto cru e decidem forma, endereços e escrita atômica nos arquivos do cliente.

use std::io;

/// Resposta da consulta de canais, com a URL efetivamente usada.
///
/// `url_final` pode diferir da URL pedida quando o adaptador descobre um endereço local
/// alternativo (por exemplo o IP do WSL quando o loopback do Windows não encaminha); o caso de
/// uso usa o host final para reescrever endereços de loopback do banco para esse host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RespostaCanais {
    /// Corpo JSON da lista.
    pub corpo: String,
    /// URL que respondeu com sucesso.
    pub url_final: String,
}

/// Fonte do JSON de canais por URL.
pub trait FonteCanais: Send + Sync {
    /// Baixa o corpo em `url` (texto UTF-8), com limite de tamanho e tempo.
    fn obter(&self, url: &str) -> io::Result<RespostaCanais>;
}
