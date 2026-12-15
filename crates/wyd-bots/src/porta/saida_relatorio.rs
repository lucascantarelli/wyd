//! Porta de saída de relatório dos bots (`B3`).
//!
//! A composição decide quando publicar; a porta só entrega o texto final ao
//! destino configurado, sem conhecer terminal nem arquivo.

/// Destino de texto de um relatório.
pub trait PortaDeSaidaRelatorio {
    /// Escreve um texto de relatório já formatado.
    fn escrever(&self, texto: &str);
}
