//! Factories por agregado e limpeza por chave (`WYDDB-033`).
//!
//! A regra é de `planejamento-0.1.0/wyd-db/specs/fixtures-e-factories.md`: o teste pede o agregado e
//! recebe o **id**, nunca escreve `1`, `42` ou `7662`. Cada factory cria o agregado inteiro — a conta
//! nasce com carteira, o personagem nasce com a versão de conteúdo que ele precisa — e registra a
//! limpeza no [`Limpeza`] que o cenário declarou.
//!
//! Duas decisões que o desenho obriga:
//!
//! - **a chave é do cenário, não do banco.** [`Chave::nova`] deriva um sufixo hexadecimal do relógio e
//!   de um contador; dois testes que rodam em paralelo nunca recebem a mesma chave, e a chave aparece
//!   no e-mail, no login e no nome do personagem. Nada de `sleep` para separar duas criações.
//! - **a limpeza não depende do teste terminar bem.** [`Limpeza`] é um guard: o `Drop` apaga o que foi
//!   criado, na ordem inversa da criação (filho antes do pai), em um thread próprio com runtime novo.
//!   O thread próprio resolve o `Drop` dentro do runtime de um teste; a ordem inversa respeita a FK.
//!
//! O que as factories **não** fazem: não criam catálogo (`content.*` é da série) e não apagam fixture
//! compartilhada — `content.content_version` é criada uma vez com `ON CONFLICT DO NOTHING` e fica.

use std::sync::atomic::{AtomicU64, Ordering};

use sqlx::PgPool;

/// Hash fictício de senha: satisfaz `ck_person_senha_hasheada` e não é segredo de ambiente.
pub const HASH: &str = "$argon2id$v=19$m=8,t=1,p=1$c2FsdGQ$Zml4dHVyZQ";

static SEQ: AtomicU64 = AtomicU64::new(0);

/// Identificador do cenário, usado em toda linha que o teste cria.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chave(String);

impl Chave {
    /// Chave única: instante em nanossegundos misturado com um contador de processo.
    pub fn nova() -> Self {
        let n = SEQ.fetch_add(1, Ordering::SeqCst);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() as u64);
        let valor = nanos ^ n.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        Self(format!("{valor:016x}"))
    }

    /// O sufixo hexadecimal que entra nas chaves naturais.
    pub fn tag(&self) -> &str {
        &self.0
    }

    /// E-mail fictício da pessoa; `ck_person_email_forma` exige `@` e domínio com ponto.
    pub fn email(&self) -> String {
        format!("{}@test.local", self.0)
    }

    /// Login de conta: `ux_account_login` é único e `ck_account_login_len` limita a 16.
    pub fn login(&self) -> String {
        format!("s{}", &self.0[..15])
    }

    /// Nome de personagem: `ux_character_nome` é único e o nome cabe em 16 caracteres.
    pub fn nome(&self) -> String {
        format!("p{}", &self.0[..15])
    }

    /// UUID determinístico para a chave de idempotência de uma concessão.
    pub fn idempotencia(&self) -> String {
        let hex = format!("{:0>32}", self.0);
        format!(
            "{}-{}-{}-{}-{}",
            &hex[0..8],
            &hex[8..12],
            &hex[12..16],
            &hex[16..20],
            &hex[20..32]
        )
    }
}

/// Um passo de limpeza: o `DELETE` e o id que ele apaga.
struct Passo {
    sql: &'static str,
    id: i64,
}

/// Guard de limpeza por chave: registra o que foi criado e apaga no `Drop`.
pub struct Limpeza {
    dsn: String,
    passos: Vec<Passo>,
}

impl Limpeza {
    /// Guard com a DSN do alvo; falha nomeando a variável se ela não existir.
    pub fn nova(dsn: impl Into<String>) -> Self {
        Self {
            dsn: dsn.into(),
            passos: Vec::new(),
        }
    }

    fn registrar(&mut self, sql: &'static str, id: i64) {
        self.passos.push(Passo { sql, id });
    }

    /// Executa a limpeza agora, na ordem inversa da criação. Devolve o erro em vez de entrar em pânico.
    pub fn desfazer(&mut self) -> Result<usize, String> {
        let passos: Vec<Passo> = std::mem::take(&mut self.passos);
        if passos.is_empty() {
            return Ok(0);
        }
        let dsn = self.dsn.clone();
        let total = passos.len();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|erro| format!("runtime de limpeza: {erro}"))?;
        runtime.block_on(async move {
            let pool = sqlx::postgres::PgPoolOptions::new()
                .max_connections(1)
                .connect(&dsn)
                .await
                .map_err(|_| "limpeza não abriu conexão; confira WYD_DB_TEST_DSN".to_string())?;
            for passo in passos.iter().rev() {
                sqlx::query(passo.sql)
                    .bind(passo.id)
                    .execute(&pool)
                    .await
                    .map_err(|erro| format!("limpeza falhou em `{}`: {erro}", passo.sql))?;
            }
            Ok(total)
        })
    }
}

impl Drop for Limpeza {
    fn drop(&mut self) {
        if self.passos.is_empty() {
            return;
        }
        // Thread própria: o `Drop` pode cair dentro de um runtime de teste, e criar runtime sobre
        // runtime entra em pânico. Aqui o runtime é novo e não há runtime ativo.
        let mut passos = std::mem::take(&mut self.passos);
        let dsn = self.dsn.clone();
        let resultado = std::thread::spawn(move || {
            let mut guarda = Limpeza {
                dsn,
                passos: std::mem::take(&mut passos),
            };
            guarda.desfazer()
        })
        .join();
        // Durante o unwind de um teste que já falhou, o pânico na limpeza abortaria o processo: a
        // falha original é a informação útil, então aqui o erro só é impresso.
        if std::thread::panicking() {
            if let Ok(Err(erro)) = resultado {
                eprintln!("limpeza por chave não concluiu: {erro}");
            }
        } else if let Ok(Err(erro)) = resultado {
            panic!("limpeza por chave falhou: {erro}");
        }
    }
}

/// Fixture de conteúdo: a linha única de `content.content_version`, devolvida pelo id.
///
/// `ck_content_version_linha_unica` fixa `id = 1`; a versão é fictícia e própria da suíte. A série
/// aplicada no CI não traz seed, então é a factory que garante a versão que o personagem referencia.
pub async fn versao_de_conteudo(pool: &PgPool) -> i16 {
    sqlx::query(
        "INSERT INTO content.content_version (id, version, note)
         VALUES (1, 1, 'fixture da suíte')
         ON CONFLICT (id) DO NOTHING",
    )
    .execute(pool)
    .await
    .expect("versão de conteúdo da fixture");
    sqlx::query_scalar("SELECT id FROM content.content_version WHERE id = 1")
        .fetch_one(pool)
        .await
        .expect("ler a versão de conteúdo da fixture")
}

/// Canal jogável (grupo 0, canal 1): `ck_server_channel_jogavel` exige os três campos de jogo.
pub async fn canal_jogavel(pool: &PgPool) {
    sqlx::query(
        "INSERT INTO game.server_channel (group_id, channel, host, max_players, maintenance, role)
         VALUES (0, 1, '127.0.0.1', 100, false, 'normal')
         ON CONFLICT (group_id, channel) DO NOTHING",
    )
    .execute(pool)
    .await
    .expect("canal jogável 0/1");
}

/// Agregado **conta**: `portal.person` com o papel pedido. Devolve o id da pessoa.
pub async fn pessoa(pool: &PgPool, chave: &Chave, papel: &str, limpeza: &mut Limpeza) -> i64 {
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO portal.person (email, password_hash, role) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(chave.email())
    .bind(HASH)
    .bind(papel)
    .fetch_one(pool)
    .await
    .unwrap_or_else(|erro| panic!("criar pessoa {}: {erro}", chave.email()));
    limpeza.registrar("DELETE FROM portal.person WHERE id = $1", id);
    id
}

/// Agregado **conta**: a vaga da pessoa e a carteira que nasce junto. Devolve o id da conta.
pub async fn conta(
    pool: &PgPool,
    chave: &Chave,
    person_id: i64,
    vaga: i16,
    limpeza: &mut Limpeza,
) -> i64 {
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO game.account (person_id, slot, login, password_hash)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(person_id)
    .bind(vaga)
    .bind(chave.login())
    .bind(HASH)
    .fetch_one(pool)
    .await
    .unwrap_or_else(|erro| panic!("criar conta {}: {erro}", chave.login()));
    limpeza.registrar("DELETE FROM game.account WHERE id = $1", id);

    sqlx::query(
        "INSERT INTO game.account_wallet (account_id, coin) VALUES ($1, 0)
         ON CONFLICT (account_id) DO NOTHING",
    )
    .bind(id)
    .execute(pool)
    .await
    .expect("carteira da conta");
    limpeza.registrar("DELETE FROM game.account_wallet WHERE account_id = $1", id);
    id
}

/// Agregado **personagem**, já ligado à versão de conteúdo da fixture. Devolve o id.
pub async fn personagem(
    pool: &PgPool,
    chave: &Chave,
    account_id: i64,
    vaga: i16,
    limpeza: &mut Limpeza,
) -> i64 {
    let versao = versao_de_conteudo(pool).await;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO game.character (account_id, slot, name, content_version)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(account_id)
    .bind(vaga)
    .bind(chave.nome())
    .bind(versao)
    .fetch_one(pool)
    .await
    .unwrap_or_else(|erro| panic!("criar personagem {}: {erro}", chave.nome()));
    limpeza.registrar("DELETE FROM game.character WHERE id = $1", id);
    id
}

/// Sessão de jogo no canal 0/1, viva ou liberada. Devolve o id.
pub async fn sessao(
    pool: &PgPool,
    account_id: i64,
    character_id: Option<i64>,
    liberada: bool,
    limpeza: &mut Limpeza,
) -> i64 {
    canal_jogavel(pool).await;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO game.session
             (account_id, character_id, group_id, channel, client_version, released_at, released_reason)
         VALUES ($1, $2, 0, 1, 1,
                 CASE WHEN $3 THEN now() ELSE NULL END,
                 CASE WHEN $3 THEN 'disconnect' ELSE NULL END)
         RETURNING id",
    )
    .bind(account_id)
    .bind(character_id)
    .bind(liberada)
    .fetch_one(pool)
    .await
    .expect("abrir sessão de jogo");
    limpeza.registrar("DELETE FROM game.session WHERE id = $1", id);
    id
}

/// Concessão em `ops.delivery_queue` no estado pedido. Devolve o id da linha.
pub async fn grant(
    pool: &PgPool,
    chave: &Chave,
    account_id: i64,
    estado: &str,
    limpeza: &mut Limpeza,
) -> i64 {
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO ops.delivery_queue (idempotency_key, kind, account_id, gold_amount, status)
         VALUES ($1::uuid, 'gold', $2, 100, $3) RETURNING id",
    )
    .bind(chave.idempotencia())
    .bind(account_id)
    .bind(estado)
    .fetch_one(pool)
    .await
    .unwrap_or_else(|erro| panic!("criar concessão {}: {erro}", chave.idempotencia()));
    limpeza.registrar("DELETE FROM ops.delivery_queue WHERE id = $1", id);
    id
}
