//! Contas do login — fonte de desenvolvimento em arquivo.
//!
//! O passo 0 do `EPROD` autentica contra um arquivo texto (`WYD_SERVER_ACCOUNTS`), uma conta por
//! linha no formato `login:hash-argon2id`; `#` comenta a linha. O hash é o mesmo `argon2id` do
//! banco (`game.account.password_hash`, migration `0005`), então a troca da fonte para o Postgres
//! não muda a verificação.
//!
//! Nunca entra senha em claro: o arquivo guarda só o hash, e o hash é gerado pelo próprio binário
//! (`--hash-senha`). Comparação de conta ignora caixa e espaços das pontas, como o `login_fold`
//! do banco.

use std::fmt;
use std::path::{Path, PathBuf};

use argon2::password_hash::{phc::PasswordHash, PasswordVerifier};
use argon2::{Argon2, PasswordHasher};

use crate::dominio::login::{normalizar_login, Recusa};
use crate::porta::contas::{ContaAutenticada, FonteContas};

/// Uma conta conhecida.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Registro {
    /// Login como veio do arquivo.
    login: String,
    /// Hash `argon2id` da senha do jogo.
    senha_hash: String,
}

/// Falha ao carregar ou usar a fonte de contas.
#[derive(Debug)]
pub enum ErroContas {
    /// Arquivo ilegível.
    Io(PathBuf, std::io::Error),
    /// Linha sem `:` ou com login vazio.
    Linha {
        /// Linha de 1 no arquivo.
        numero: usize,
        /// O que está errado nela.
        motivo: String,
    },
    /// Hash que não é `argon2id`.
    Hash {
        /// Conta dona do hash.
        login: String,
        /// O que está errado no hash.
        motivo: String,
    },
}

impl fmt::Display for ErroContas {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(caminho, erro) => write!(f, "{}: {erro}", caminho.display()),
            Self::Linha { numero, motivo } => write!(f, "linha {numero}: {motivo}"),
            Self::Hash { login, motivo } => write!(f, "hash de {login}: {motivo}"),
        }
    }
}

impl std::error::Error for ErroContas {}

/// Fonte de contas do processo.
#[derive(Debug, Clone)]
pub struct Contas {
    registros: Vec<Registro>,
}

impl Contas {
    /// Lê o arquivo de contas.
    pub fn de_arquivo(caminho: &Path) -> Result<Self, ErroContas> {
        let texto = std::fs::read_to_string(caminho)
            .map_err(|erro| ErroContas::Io(caminho.to_path_buf(), erro))?;
        Self::de_texto(&texto)
    }

    /// Interpreta o conteúdo no formato `login:hash` (linhas `#` são comentário).
    pub fn de_texto(texto: &str) -> Result<Self, ErroContas> {
        let mut registros = Vec::new();
        for (indice, linha) in texto.lines().enumerate() {
            let linha = linha.trim();
            if linha.is_empty() || linha.starts_with('#') {
                continue;
            }
            let (login, hash) = linha.split_once(':').ok_or_else(|| ErroContas::Linha {
                numero: indice + 1,
                motivo: "esperado login:hash".to_string(),
            })?;
            let login = login.trim();
            if login.is_empty() {
                return Err(ErroContas::Linha {
                    numero: indice + 1,
                    motivo: "login vazio".to_string(),
                });
            }
            let hash = hash.trim();
            // Valida o hash agora: erro de digitação no arquivo não vira recusa silenciosa.
            PasswordHash::new(hash).map_err(|erro| ErroContas::Hash {
                login: login.to_string(),
                motivo: erro.to_string(),
            })?;
            registros.push(Registro {
                login: login.to_string(),
                senha_hash: hash.to_string(),
            });
        }
        Ok(Self { registros })
    }

    /// Quantas contas a fonte tem.
    #[must_use]
    fn len(&self) -> usize {
        self.registros.len()
    }

    /// Confere login e senha; a senha vem do fio (`[u8; 12]`) e é comparada sem os `NUL`.
    fn conferir(&self, login: &str, senha: &[u8]) -> Result<&Registro, Recusa> {
        let procurado = normalizar_login(login);
        let registro = self
            .registros
            .iter()
            .find(|registro| normalizar_login(&registro.login) == procurado)
            .ok_or(Recusa::ContaDesconhecida)?;
        let senha = String::from_utf8_lossy(wyd_protocol::nul_trimmed(senha)).to_string();
        if senha.is_empty() {
            return Err(Recusa::SenhaIncorreta);
        }
        let hash = PasswordHash::new(&registro.senha_hash).map_err(|_| Recusa::SenhaIncorreta)?;
        Argon2::default()
            .verify_password(senha.as_bytes(), &hash)
            .map_err(|_| Recusa::SenhaIncorreta)?;
        Ok(registro)
    }
}

impl FonteContas for Contas {
    fn conferir(&self, login: &str, senha: &[u8]) -> Result<ContaAutenticada, Recusa> {
        Contas::conferir(self, login, senha)
            .map(|registro| ContaAutenticada::nova(registro.login.clone()))
    }

    fn total(&self) -> usize {
        self.len()
    }
}

/// Gera o hash `argon2id` de uma senha (usado por `--hash-senha`).
pub fn hash_de_senha(senha: &str) -> Result<String, ErroContas> {
    // O `password-hash` 0.6 escolhe o sal aleatório dentro de `hash_password`.
    Argon2::default()
        .hash_password(senha.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|erro| ErroContas::Hash {
            login: "(novo)".to_string(),
            motivo: erro.to_string(),
        })
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::dominio::login::Recusa;

    fn fonte(senha: &str) -> Contas {
        let hash = hash_de_senha(senha).expect("hash");
        Contas::de_texto(&format!("# dev\nteste01:{hash}\n")).expect("fonte")
    }

    #[test]
    fn senha_certa_aceita_e_senha_errada_recusa() {
        let contas = fonte("teste1234");
        assert!(contas.conferir("teste01", b"teste1234\0\0\0").is_ok());
        assert_eq!(
            contas.conferir("teste01", b"errada00000\0"),
            Err(Recusa::SenhaIncorreta)
        );
        assert_eq!(
            contas.conferir("naoexiste", b"teste1234\0\0\0"),
            Err(Recusa::ContaDesconhecida)
        );
    }

    #[test]
    fn login_ignora_caixa_e_espacos() {
        let contas = fonte("teste1234");
        assert!(contas.conferir("  TESTE01 ", b"teste1234\0\0\0").is_ok());
        assert_eq!(contas.len(), 1);
    }

    #[test]
    fn senha_vazia_e_recusada_sem_consultar_hash() {
        let contas = fonte("teste1234");
        assert_eq!(
            contas.conferir("teste01", b"\0\0\0\0\0\0\0\0\0\0\0\0"),
            Err(Recusa::SenhaIncorreta)
        );
    }

    #[test]
    fn linha_sem_hash_e_erro_de_arquivo() {
        assert!(Contas::de_texto("sem_hash\n").is_err());
        assert!(Contas::de_texto("conta:nao-e-argon2\n").is_err());
    }
}
