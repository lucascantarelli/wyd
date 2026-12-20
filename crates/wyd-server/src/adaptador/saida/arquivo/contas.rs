//! Contas do login — fonte de desenvolvimento em arquivo.
//!
//! O passo 0 do `EPROD` autentica contra um arquivo texto (`WYD_SERVER_ACCOUNTS`), uma conta por
//! linha no formato `login:hash-argon2id[:pin_hash-argon2id]`; `#` comenta a linha. O hash de
//! senha é o mesmo `argon2id` do banco (`game.account.password_hash`, migration `0005`), então a
//! troca da fonte para o Postgres não muda a verificação. O terceiro campo, opcional, guarda o
//! hash `argon2id` da senha numérica (PIN) usado pelo handler `_MSG_AccountSecure` (`0x0FDE`).
//!
//! Nunca entra senha nem PIN em claro: o arquivo guarda só os hashes, gerados pelo próprio
//! binário (`--hash-senha`/`wyd-captura contas`). Comparação de conta ignora caixa e espaços das
//! pontas, como o `login_fold` do banco.

use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use argon2::password_hash::{phc::PasswordHash, PasswordVerifier};
use argon2::{Argon2, PasswordHasher};

use crate::dominio::login::{normalizar_login, Recusa};
use crate::dominio::pin::{ErroPin, ResultadoPin};
use crate::porta::contas::{ContaAutenticada, FonteContas};

mod pin;

/// Uma conta conhecida.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Registro {
    /// Login como veio do arquivo.
    login: String,
    /// Hash `argon2id` da senha do jogo.
    senha_hash: String,
    /// Hash `argon2id` do PIN; `None` quando a conta ainda não tem PIN.
    pin_hash: Option<String>,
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
#[derive(Debug)]
pub struct Contas {
    registros: Mutex<Vec<Registro>>,
    tentativas: Mutex<HashMap<String, pin::Tentativas>>,
}

fn validar_hash(login: &str, campo: &str, hash: &str) -> Result<(), ErroContas> {
    if !hash.starts_with("$argon2id$") {
        return Err(ErroContas::Hash {
            login: login.to_string(),
            motivo: format!("{campo} não é argon2id"),
        });
    }
    PasswordHash::new(hash).map_err(|erro| ErroContas::Hash {
        login: login.to_string(),
        motivo: format!("{campo}: {erro}"),
    })?;
    Ok(())
}

impl Contas {
    /// Lê o arquivo de contas.
    pub fn de_arquivo(caminho: &Path) -> Result<Self, ErroContas> {
        let texto = std::fs::read_to_string(caminho)
            .map_err(|erro| ErroContas::Io(caminho.to_path_buf(), erro))?;
        Self::de_texto(&texto)
    }

    /// Interpreta o conteúdo no formato `login:hash[:pin_hash]` (linhas `#` são comentário).
    pub fn de_texto(texto: &str) -> Result<Self, ErroContas> {
        let mut registros = Vec::new();
        for (indice, linha) in texto.lines().enumerate() {
            let linha = linha.trim();
            if linha.is_empty() || linha.starts_with('#') {
                continue;
            }
            let numero = indice + 1;
            let mut partes = linha.split(':');
            let login = partes.next().unwrap_or("").trim();
            if login.is_empty() {
                return Err(ErroContas::Linha {
                    numero,
                    motivo: "login vazio".to_string(),
                });
            }
            let senha_hash = partes.next().ok_or_else(|| ErroContas::Linha {
                numero,
                motivo: "esperado login:hash[:pin_hash]".to_string(),
            })?;
            let pin_hash = partes.next().map(str::trim);
            if partes.next().is_some() {
                return Err(ErroContas::Linha {
                    numero,
                    motivo: "campos demais (esperado login:hash[:pin_hash])".to_string(),
                });
            }
            let senha_hash = senha_hash.trim();
            validar_hash(login, "senha", senha_hash)?;
            let pin_hash = match pin_hash {
                Some("") => {
                    return Err(ErroContas::Linha {
                        numero,
                        motivo: "pin vazio".to_string(),
                    });
                }
                Some(hash) => {
                    validar_hash(login, "pin", hash)?;
                    Some(hash.to_string())
                }
                None => None,
            };
            registros.push(Registro {
                login: login.to_string(),
                senha_hash: senha_hash.to_string(),
                pin_hash,
            });
        }
        Ok(Self {
            registros: Mutex::new(registros),
            tentativas: Mutex::new(HashMap::new()),
        })
    }

    /// Quantas contas a fonte tem.
    #[must_use]
    fn len(&self) -> usize {
        self.registros
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .len()
    }

    /// Confere login e senha; a senha vem do fio (`[u8; 12]`) e é comparada sem os `NUL`.
    fn conferir(&self, login: &str, senha: &[u8]) -> Result<String, Recusa> {
        let procurado = normalizar_login(login);
        let (login_canonico, hash) = {
            let registros = self
                .registros
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let registro = registros
                .iter()
                .find(|registro| normalizar_login(&registro.login) == procurado)
                .ok_or(Recusa::ContaDesconhecida)?;
            (registro.login.clone(), registro.senha_hash.clone())
        };
        let senha = String::from_utf8_lossy(wyd_protocol::nul_trimmed(senha)).to_string();
        if senha.is_empty() {
            return Err(Recusa::SenhaIncorreta);
        }
        let hash = PasswordHash::new(&hash).map_err(|_| Recusa::SenhaIncorreta)?;
        Argon2::default()
            .verify_password(senha.as_bytes(), &hash)
            .map_err(|_| Recusa::SenhaIncorreta)?;
        Ok(login_canonico)
    }
}

impl FonteContas for Contas {
    fn conferir(&self, login: &str, senha: &[u8]) -> Result<ContaAutenticada, Recusa> {
        Contas::conferir(self, login, senha).map(ContaAutenticada::nova)
    }

    fn pin_configurado(&self, login: &str) -> bool {
        Contas::pin_configurado(self, login)
    }

    fn conferir_pin(&self, login: &str, digitos: &[u8]) -> Result<ResultadoPin, ErroPin> {
        Contas::conferir_pin(self, login, digitos)
    }

    fn alterar_pin(&self, login: &str, novo: &[u8]) -> Result<ResultadoPin, ErroPin> {
        Contas::alterar_pin(self, login, novo)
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

/// Gera o hash `argon2id` de um PIN numérico.
pub fn hash_de_pin(pin: &str) -> Result<String, ErroContas> {
    hash_de_senha(pin)
}

#[cfg(test)]
mod testes;
