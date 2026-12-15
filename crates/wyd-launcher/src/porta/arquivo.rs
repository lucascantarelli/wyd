//! Porta de acesso a arquivos — a aplicação não chama `std::fs`.
//!
//! Operações mínimas usadas por verificação, patch, configuração e abertura do jogo. O adaptador
//! local (`crate::adaptador::arquivo::ArquivoLocal`) implementa o contrato; os testes usam um
//! dublê em memória.

use std::io;
use std::path::Path;

/// Operações de arquivo necessárias aos casos de uso do launcher.
pub trait Arquivo {
    /// Lê o arquivo inteiro; `Ok(None)` quando o caminho não existe.
    fn ler(&self, caminho: &Path) -> io::Result<Option<Vec<u8>>>;

    /// Escreve `bytes` no caminho, sobrescrevendo o conteúdo anterior.
    fn escrever(&self, caminho: &Path, bytes: &[u8]) -> io::Result<()>;

    /// Cria o diretório (e os pais) no caminho indicado.
    fn criar_diretorios(&self, caminho: &Path) -> io::Result<()>;

    /// Renomeia `origem` para `destino`.
    fn renomear(&self, origem: &Path, destino: &Path) -> io::Result<()>;

    /// Renomeia `origem` sobre `destino`, tolerando destino existente (Windows remove e repete).
    fn substituir(&self, origem: &Path, destino: &Path) -> io::Result<()>;

    /// Remove o arquivo no caminho.
    fn remover(&self, caminho: &Path) -> io::Result<()>;

    /// `true` quando o caminho existe.
    fn existe(&self, caminho: &Path) -> bool;

    /// `true` quando o caminho existe e é um arquivo regular.
    fn eh_arquivo(&self, caminho: &Path) -> bool;
}
