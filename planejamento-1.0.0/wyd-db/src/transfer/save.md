> Pergunta: "como o save grava o lote inteiro ou nada, e como o shutdown não deixa lote em memória?"
> Público: Desenvolvedor do `wyd-db` e do `wyd-server`
> Dono: equipe do `wyd-db`
> Base: `docs/specs/fluxos/carregamento-e-save.md` §4–§5 e §8; `migrations/0035_game_character_save.md`; `docs/roadmap/WYDDB-017.md` e `WYDDB-021.md`
> Revisado em: 2026-12-02

**Estado:** aceito (2026-12-02); implementado em `crates/wyd-db/src/transfer/save.rs`.

# `src/transfer/save.rs` — lote de save e fechamento

## 1. Responsabilidade

Gravar o estado do personagem em **uma transação por lote**, com versão otimista, e oferecer a fila de
lotes que o shutdown drena. O erro nomeia o personagem pelo identificador, nunca pelo nome.

**Não é:** regra de jogo, cache de personagem, tamanho de lote, timeout de produção ou retry decididos.

## 2. `save_batch`

```rust
pub struct CharacterSave {
    pub character_id: i64,
    pub account_id: i64,
    pub expected_version: i64,
    pub character: CharacterFields,   // level, exp, coin, magic, máscara, bônus, critical, save_mana
    pub position: Option<(i16, i16)>, // pos_x, pos_y — nulo é “não sabe onde está”
    pub status: StatusFields,
    pub scores: ScoresFields,
    pub special: SpecialFields,
    pub short_skill: ShortSkillFields,
}

pub struct SaveReceipt { pub character_id: i64, pub version: i64 }

pub enum SaveError {
    NotFound { character_id: i64, account_id: i64 },
    VersionConflict { character_id: i64, expected: i64, actual: i64 },
    Invariant { character_id: i64, detail: String },   // constraint nomeada ou linha 1:1 ausente
    Unavailable { detail: String },
}

pub async fn save_batch(pool: &sqlx::PgPool, save: &CharacterSave)
    -> Result<SaveReceipt, SaveError>;
```

| Passo | Instrução | Efeito |
|---|---|---|
| 1 | `UPDATE game.character … SET version = version + 1 WHERE id=$1 AND account_id=$2 AND version=$3` | CAS; `None` interrompe |
| 2 | leitura da versão quando o CAS não achou | distingue `NotFound` de `VersionConflict` |
| 3 | `UPDATE character_status` | `0` linhas é `Invariant` |
| 4 | `UPDATE character_scores` | idem |
| 5 | `UPDATE character_special` | idem |
| 6 | `UPDATE character_short_skill` | idem |
| 7 | `COMMIT` | tudo ou nada |

O lote **não** inclui `content_version` (versão de catálogo), `updated_at` (carimbo de trigger),
`deleted_at` nem inventário: não há decisão de modelo para esses campos neste caminho.

## 3. Fila e shutdown

```rust
pub struct SaveQueue { /* aceita, pendentes, fechada */ }

impl SaveQueue {
    pub fn new() -> Self;
    pub fn enqueue(&self, save: CharacterSave) -> Result<(), EnqueueError>;
    pub fn is_accepting(&self) -> bool;
    pub fn is_closed(&self) -> bool;
}

pub struct ShutdownReport {
    pub flushed: usize,
    pub discarded: usize,
    pub deliveries_pending: i64,
    pub timed_out: bool,
}

impl ShutdownReport { pub fn summary(&self) -> String; }

pub async fn shutdown<F, Fut, E>(
    queue: &SaveQueue,
    timeout: std::time::Duration,
    write: F,
    deliveries_pending: i64,
) -> ShutdownReport
where F: FnMut(CharacterSave) -> Fut, Fut: Future<Output = Result<SaveReceipt, E>>;
```

Ordem do contrato: **parar de aceitar** (`take_batch` desliga a entrada) → gravar o lote → **fechar**
a fila → devolver o relatório. O timeout é o que o chamador já tem configurado; o crate não fixa
número. Cada lote que falha ou estoura o prazo entra em `discarded` — descarte **explícito**, não
silencioso.

`summary()` é o texto do log final, com três contagens:
`shutdown: N lote(s) gravado(s), M descartado(s), P entrega(s) pendente(s)`.

## 4. Invariantes

| Invariante | Prova |
|---|---|
| lote grava todos os campos ou nenhum | `save_grava_tudo_ou_nada` |
| duas versões concorrentes não se sobrescrevem | `save_duas_versoes_concorrentes_nao_se_sobrescrevem` |
| trabalho em voo é gravado ou descartado explicitamente | `shutdown_grava_lote_em_voo`, `shutdown_descarta_explicito_e_respeita_timeout` |
| a fila não é fechada antes da gravação | `shutdown_nao_fecha_fila_antes_da_gravacao` |

Os cinco casos acima estão em `crates/wyd-db/tests/sistema/repo_casos.rs`, dentro do alvo `sistema_pg`.
| o erro não expõe PII | `Debug`/`Display` só têm identificador e constraint |

## 5. O que esta página não decide

- Tamanho de lote, timeout de produção, política de retry e checkpoint periódico.
- Checkpoint de posição a cada passo: `LCORE-02` só fixa o release da sessão.
- Save de inventário: fora de C4 (`carregamento-e-save.md` §6).
