use crate::modelo::manifesto::SCHEMA;

/// Falha de forma do manifesto — sempre anterior a qualquer leitura de arquivo.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ManifestError {
    /// JSON malformado na leitura do manifesto.
    #[error("JSON inválido: {0}")]
    Json(String),
    /// Schema diferente do suportado.
    #[error("schema {0} não suportado (esperado {SCHEMA})")]
    Schema(u32),
    /// Canal fora de `stable`/`beta`.
    #[error("canal desconhecido: {0}")]
    Channel(String),
    /// Campo obrigatório vazio.
    #[error("campo vazio: {0}")]
    Empty(&'static str),
    /// Versão que não segue semver `MAJOR.MINOR.PATCH`.
    #[error("`{campo}` não é semver MAJOR.MINOR.PATCH: {valor}")]
    Semver {
        /// Nome do campo com a versão inválida.
        campo: &'static str,
        /// Valor recebido.
        valor: String,
    },
    /// `client_build` que não é SHA-256 de 64 hex.
    #[error("`client_build` não é SHA-256: {0}")]
    ClientBuild(String),
    /// Manifesto sem nenhum arquivo.
    #[error("manifesto sem arquivos")]
    NoFiles,
    /// Caminho relativo inválido ou que escapa da raiz.
    #[error("caminho inválido no manifesto: {0}")]
    Path(String),
    /// Dois arquivos declaram o mesmo caminho.
    #[error("caminho repetido no manifesto: {0}")]
    DuplicatePath(String),
    /// `sha256` que não é 64 hex minúsculos.
    #[error("`sha256` inválido para {path}: esperado 64 hex minúsculos")]
    Sha256 {
        /// Caminho do arquivo com hash inválido.
        path: String,
    },
    /// `url` que não usa https.
    #[error("`url` não é https para {0}")]
    Url(String),
}
