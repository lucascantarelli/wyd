//! Contas do login: `game.account` no PostgreSQL, sem fonte alternativa.
//!
//! A fonte é **única**: `game.account` (migration `0005`), com o hash `argon2id` que o
//! `ck_account_senha_hasheada` exige. Não existe arquivo, lista em memória nem fallback: sem banco
//! o processo não publica login — recusar todo mundo com uma lista vazia esconderia o defeito.
//!
//! A conta de desenvolvimento nasce de **variáveis de ambiente** (`WYD_SEED_*`), como o legado fazia
//! com o staff do portal (`PORTAL_ADMIN_USER`/`PORTAL_ADMIN_PASSWORD` + `WYD_SEED_STAFF`, em
//! `deprecated/crates/wyd-admin/src/main.rs` §`seed_staff`) e como o `docker-compose` injetava o
//! resto: e-mail, senha do portal, login do jogo, senha do jogo e PIN. O caminho é idempotente
//! (`ON CONFLICT ... DO UPDATE`): rodar de novo **rotaciona** a credencial de dev sem duplicar
//! pessoa nem conta.
//!
//! Nada de segredo em log: o comando imprime só o login semeado.

use std::fmt;
use std::time::Duration;

use argon2::password_hash::{PasswordHash, PasswordVerifier, SaltString};
use argon2::{Argon2, PasswordHasher};
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::Row;
use tokio::runtime::Runtime;

/// Prazo para o banco responder uma credencial (login não fica pendurado em banco lento).
const PRAZO_BANCO: Duration = Duration::from_secs(5);

/// Conta autenticada no login.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conta {
    /// Login como está no banco (o `login_fold` é o critério de busca).
    pub login: String,
    /// Hash do PIN (`NULL` = conta sem segunda senha).
    pub pin_hash: Option<String>,
}

/// Motivo da recusa — todos viram a mesma resposta no fio, mas `reason=` distinto no log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Falha {
    /// Não existe conta com esse login.
    ContaDesconhecida,
    /// A conta existe e a senha não confere.
    SenhaIncorreta,
    /// Conta fechada ou bloqueada por tentativas.
    ContaBloqueada,
    /// PIN não confere.
    PinIncorreto,
    /// PIN exigido e não enviado (pacote de personagem antes da segunda senha).
    PinAusente,
    /// O banco não respondeu: não é veredito de credencial.
    Banco,
}

impl Falha {
    /// Rótulo estável para o log (`reason=`).
    #[must_use]
    pub fn como_str(self) -> &'static str {
        match self {
            Self::ContaDesconhecida => "conta_inexistente",
            Self::SenhaIncorreta => "senha_incorreta",
            Self::ContaBloqueada => "conta_bloqueada",
            Self::PinIncorreto => "pin_incorreto",
            Self::PinAusente => "pin_ausente",
            Self::Banco => "banco_indisponivel",
        }
    }
}

/// Falha de configuração, banco ou hash.
#[derive(Debug)]
pub enum ErroContas {
    /// DSN ausente ou inválida.
    Config(String),
    /// Banco inacessível ou consulta recusada.
    Db(String),
    /// Hash não gerado/ilegível.
    Hash(String),
}

impl fmt::Display for ErroContas {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(m) => write!(f, "configuração: {m}"),
            Self::Db(m) => write!(f, "banco: {m}"),
            Self::Hash(m) => write!(f, "hash: {m}"),
        }
    }
}

impl std::error::Error for ErroContas {}

/// Porta de contas do processo (pool + runtime próprio; o listener é síncrono).
pub struct Contas {
    pool: PgPool,
    runtime: Runtime,
}

impl Contas {
    /// Abre o pool. A DSN vem de `WYD_SERVER_DSN` — não há default.
    pub fn conectar(dsn: &str) -> Result<Self, ErroContas> {
        if dsn.trim().is_empty() {
            return Err(ErroContas::Config("WYD_SERVER_DSN vazia".to_string()));
        }
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .map_err(|e| ErroContas::Config(format!("runtime: {e}")))?;
        let pool = runtime
            .block_on(
                PgPoolOptions::new()
                    .max_connections(4)
                    .acquire_timeout(PRAZO_BANCO)
                    .connect(dsn),
            )
            .map_err(|e| ErroContas::Db(e.to_string()))?;
        Ok(Self { pool, runtime })
    }

    /// Confere login e senha contra `game.account`.
    ///
    /// Busca pelo `login_fold` (o índice único do schema), exige `status = 'active'` e bloqueio
    /// vencido; a senha vem do fio (`[u8; 12]`) e é comparada sem os `NUL`.
    pub fn conferir(&self, login: &str, senha: &[u8]) -> Result<Conta, Falha> {
        let chave = login.trim().to_lowercase();
        if chave.is_empty() {
            return Err(Falha::ContaDesconhecida);
        }
        let senha = String::from_utf8_lossy(sem_nul(senha)).to_string();
        if senha.is_empty() {
            return Err(Falha::SenhaIncorreta);
        }
        let linha = match self.consulta(
            "SELECT login, password_hash, pin_hash, status,
                    (login_locked_until IS NOT NULL AND login_locked_until > now()) AS bloqueada
               FROM game.account
              WHERE login_fold = $1",
            &chave,
        ) {
            Ok(linha) => linha.ok_or(Falha::ContaDesconhecida)?,
            Err(detalhe) => {
                eprintln!("level=warn event=login result=erro_banco motivo={detalhe}");
                return Err(Falha::Banco);
            }
        };
        let status: String = linha.get("status");
        let bloqueada: bool = linha.get("bloqueada");
        if status != "active" || bloqueada {
            return Err(Falha::ContaBloqueada);
        }
        let hash: String = linha.get("password_hash");
        conferir_hash(&senha, &hash).map_err(|_| Falha::SenhaIncorreta)?;
        Ok(Conta {
            login: linha.get("login"),
            pin_hash: linha.get("pin_hash"),
        })
    }

    /// Confere o PIN (`_MSG_AccountSecure`) da conta já autenticada.
    ///
    /// Conta sem PIN não exige segunda senha: o cliente 7662 segue direto para a seleção.
    pub fn conferir_pin(&self, conta: &Conta, token: &[u8]) -> Result<(), Falha> {
        let Some(hash) = conta.pin_hash.as_deref() else {
            return Ok(());
        };
        let pin = String::from_utf8_lossy(sem_nul(token)).to_string();
        if pin.is_empty() {
            return Err(Falha::PinAusente);
        }
        conferir_hash(&pin, hash).map_err(|_| Falha::PinIncorreto)
    }

    /// Registra o login aceito (`last_login_at`), sem tocar em senha.
    pub fn marcar_login(&self, login: &str) {
        let chave = login.trim().to_lowercase();
        let _ = self.runtime.block_on(
            sqlx::query("UPDATE game.account SET last_login_at = now() WHERE login_fold = $1")
                .bind(&chave)
                .execute(&self.pool),
        );
    }

    /// Semeia (ou rotaciona) a conta de desenvolvimento a partir das variáveis `WYD_SEED_*`.
    ///
    /// Pessoa do portal → conta de jogo → carteira, em transação: ou as três linhas existem com o
    /// hash novo, ou nada muda.
    pub fn semear_dev(&self, dados: &DadosDev) -> Result<(), ErroContas> {
        let senha_portal = hash_de_senha(&dados.senha_portal).map_err(ErroContas::Hash)?;
        let senha_jogo = hash_de_senha(&dados.senha_jogo).map_err(ErroContas::Hash)?;
        let pin = match dados.pin.as_deref() {
            Some(pin) if !pin.trim().is_empty() => {
                Some(hash_de_senha(pin).map_err(ErroContas::Hash)?)
            }
            _ => None,
        };
        self.runtime
            .block_on(async {
                let mut tx = self.pool.begin().await?;
                let pessoa: i64 = sqlx::query_scalar(
                    "INSERT INTO portal.person (email, password_hash, role, status, email_verified_at)
                     VALUES ($1, $2, 'member', 'active', now())
                     ON CONFLICT (email_fold) DO UPDATE
                         SET password_hash = EXCLUDED.password_hash,
                             status = 'active',
                             closed_at = NULL,
                             updated_at = now()
                     RETURNING id",
                )
                .bind(dados.email.trim())
                .bind(&senha_portal)
                .fetch_one(&mut *tx)
                .await?;
                let conta: i64 = sqlx::query_scalar(
                    "INSERT INTO game.account (person_id, slot, login, password_hash, pin_hash, role)
                     VALUES ($1, 1, $2, $3, $4, 'player')
                     ON CONFLICT (login_fold) DO UPDATE
                         SET password_hash = EXCLUDED.password_hash,
                             pin_hash = EXCLUDED.pin_hash,
                             status = 'active',
                             closed_at = NULL,
                             updated_at = now()
                     RETURNING id",
                )
                .bind(pessoa)
                .bind(dados.login.trim())
                .bind(&senha_jogo)
                .bind(pin.as_deref())
                .fetch_one(&mut *tx)
                .await?;
                sqlx::query(
                    "INSERT INTO game.account_wallet (account_id, coin) VALUES ($1, 0)
                     ON CONFLICT (account_id) DO NOTHING",
                )
                .bind(conta)
                .execute(&mut *tx)
                .await?;
                tx.commit().await
            })
            .map_err(|e: sqlx::Error| ErroContas::Db(e.to_string()))
    }

    /// Uma linha ou `None`; erro de banco sobe como texto (quem chama loga e recusa).
    fn consulta(
        &self,
        sql: &'static str,
        chave: &str,
    ) -> Result<Option<sqlx::postgres::PgRow>, String> {
        self.runtime
            .block_on(sqlx::query(sql).bind(chave).fetch_optional(&self.pool))
            .map_err(|e| e.to_string())
    }
}

/// Dados da conta de desenvolvimento, todos de ambiente.
#[derive(Debug, Clone)]
pub struct DadosDev {
    /// `WYD_SEED_EMAIL` — e-mail da pessoa no portal.
    pub email: String,
    /// `WYD_SEED_SENHA` — senha da pessoa no portal.
    pub senha_portal: String,
    /// `WYD_SEED_LOGIN` — login da conta de jogo.
    pub login: String,
    /// `WYD_SEED_SENHA_JOGO` — senha da conta de jogo.
    pub senha_jogo: String,
    /// `WYD_SEED_PIN` — PIN (opcional; vazio = conta sem segunda senha).
    pub pin: Option<String>,
}

impl DadosDev {
    /// Lê o ambiente. Falta de qualquer campo obrigatório é erro, não default silencioso.
    pub fn do_ambiente() -> Result<Self, ErroContas> {
        let obrigatorio = |nome: &str| {
            std::env::var(nome)
                .ok()
                .filter(|v| !v.trim().is_empty())
                .ok_or_else(|| ErroContas::Config(format!("{nome} ausente")))
        };
        Ok(Self {
            email: obrigatorio("WYD_SEED_EMAIL")?,
            senha_portal: obrigatorio("WYD_SEED_SENHA")?,
            login: obrigatorio("WYD_SEED_LOGIN")?,
            senha_jogo: obrigatorio("WYD_SEED_SENHA_JOGO")?,
            pin: std::env::var("WYD_SEED_PIN")
                .ok()
                .filter(|v| !v.trim().is_empty()),
        })
    }
}

/// Gera o hash `argon2id` de uma senha ou PIN (usado pelo seed e por `--hash-senha`).
pub fn hash_de_senha(senha: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut argon2::password_hash::rand_core::OsRng);
    Argon2::default()
        .hash_password(senha.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|e| e.to_string())
}

/// Os campos de senha do fio são `char[N]` com `NUL` no fim.
fn sem_nul(bytes: &[u8]) -> &[u8] {
    let fim = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
    &bytes[..fim]
}

/// Confere texto contra hash `argon2id`.
fn conferir_hash(texto: &str, hash: &str) -> Result<(), String> {
    let parsed = PasswordHash::new(hash).map_err(|e| e.to_string())?;
    Argon2::default()
        .verify_password(texto.as_bytes(), &parsed)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn hash_gerado_confere_e_recusa_texto_errado() {
        let hash = hash_de_senha("teste1234").expect("hash");
        assert!(conferir_hash("teste1234", &hash).is_ok());
        assert!(conferir_hash("errada", &hash).is_err());
        assert!(hash.starts_with("$argon2id$"), "{hash}");
    }

    #[test]
    fn rotulo_de_falha_e_estavel() {
        assert_eq!(Falha::ContaDesconhecida.como_str(), "conta_inexistente");
        assert_eq!(Falha::SenhaIncorreta.como_str(), "senha_incorreta");
        assert_eq!(Falha::PinIncorreto.como_str(), "pin_incorreto");
    }
}
