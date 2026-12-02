> Pergunta: "como um grant vira efeito no quente uma única vez e o que acontece quando é inválido?"
> Público: Desenvolvedor do `wyd-db` e do `wyd-server`
> Dono: equipe do `wyd-db`
> Base: `docs/specs/fluxos/concessao-de-grant.md` §1–§5; `docs/specs/estados/grant.md`; `migrations/0012_ops_delivery.md`; `docs/roadmap/WYDDB-019.md`
> Revisado em: 2026-12-02

**Estado:** aceito (2026-12-02); implementado em `crates/wyd-db/src/repo/grants.rs`.

# `src/repo/grants.rs` — aplicação idempotente do grant

## 1. Responsabilidade

Receber um pedido de grant com chave estável, gravar a linha em `ops.delivery_queue`, aplicar o efeito
em `game` e fechar a linha como `applied` — **tudo numa transação**. Repetir a mesma chave devolve
`Duplicate` e não aplica de novo.

**Não é:** enfileiramento do BFF (o portal usa `INSERT` direto), dreno em lote (`delivery`), retry
automático ou regra de preço e item.

## 2. API pública

```rust
pub enum GrantKind { Item, Gold, Level }

pub struct GrantRequest {
    pub idempotency_key: String,
    pub kind: GrantKind,
    pub account_id: Option<i64>,
    pub character_id: Option<i64>,
    pub item_index: Option<i32>,
    pub qty: Option<i32>,
    pub amount: Option<i64>,
    pub level_delta: Option<i32>,
}

pub struct GrantReceipt { pub delivery_id: i64, pub replayed: bool }

pub enum GrantError {
    Duplicate { delivery_id: i64 },
    Invalid(GrantViolation),
    Unavailable { detail: String },
}

pub async fn apply(pool: &sqlx::PgPool, request: &GrantRequest)
    -> Result<GrantReceipt, GrantError>;
```

Construtores fechados: `GrantRequest::item(key, character_id, item_index, qty)`,
`GrantRequest::gold(key, account_id, amount)` e `GrantRequest::level(key, character_id, delta)`.

## 3. Sequência da transação

| Passo | Instrução | Efeito |
|---|---|---|
| 1 | `INSERT … ON CONFLICT (idempotency_key) DO NOTHING` | cria `pending` ou revela a chave existente |
| 2 | `UPDATE … SET status='claimed', claimed_at=now()` | marca antes de aplicar (`M25`) |
| 3 | efeito por `kind` | item, ouro ou nível |
| 4 | `UPDATE … SET status='applied', closed_at=now()` | fecha depois do efeito |
| 5 | `COMMIT` | efeito e marcação sobem juntos |

Chave existente em `applied` ou `failed` → `Duplicate`. Chave existente em `pending` é reivindicada e
aplicada (retry do mesmo pedido antes do primeiro fechamento).

## 4. Regras do efeito

| `kind` | Destino | Regra aplicada | Recusa |
|---|---|---|---|
| `item` | personagem | ocupa o primeiro slot livre (0–79) com `qty` | personagem ausente/excluído, conta bloqueada, mochila cheia |
| `gold` | conta | crédito na carteira + linha em `account_ledger` | conta ausente/fechada/bloqueada, teto de 32 bits |
| `level` | personagem | `level = level + delta` e `version + 1` | personagem ausente/excluído, conta bloqueada, nível acima de 400 |

O grant de `item` **não agrupa** com pilha existente: agrupamento é regra de catálogo não decidida.
Grant de nível que passaria de 400 é **recusado** (`LevelOverflow`), não truncado: o teto do `CHECK`
(`0006`) não pode engolir delta em silêncio.

## 5. Erros

| Variante | Quando | Escrita |
|---|---|---|
| `Duplicate` | a chave já foi fechada | nenhuma |
| `Invalid` | destino, estado ou campo incoerente com `kind` | nenhuma: o rollback desfaz a linha `pending` |
| `Unavailable` | driver, conexão ou commit incerto | a transação não commita |

`Duplicate` e `Invalid` são **códigos distintos**; o chamador não compara texto de mensagem.

## 6. Invariantes

| Invariante | Prova |
|---|---|
| mesma chave aplica uma vez | `grant_aplica_uma_vez_por_chave` em `tests/sistema/repo_casos.rs` |
| inválido não deixa linha nem efeito | `grant_invalido_nao_grava_nada` no mesmo arquivo |
| o dreno não escreve `ops.idempotency_record` | nenhuma instrução do arquivo cita a tabela |
| o arquivo não toca `portal` | `rg -n portal crates/wyd-db/src/repo/grants.rs` vazio |
| a chave é do pedido | `idempotency_key` é `String` recebida, nunca gerada aqui |

## 7. O que esta página não decide

- Quem pode conceder e por qual rota (é do `wyd-admin`).
- Limite de tentativas, prazo em `claimed` e devolução de linha órfã.
- Destino em baú de conta: `kind = 'item'` exige personagem.
