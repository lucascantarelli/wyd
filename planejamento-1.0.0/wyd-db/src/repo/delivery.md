> Pergunta: "quem drena a fila, em que ordem marca a linha e o que acontece quando o efeito falha?"
> Público: Desenvolvedor do `wyd-db` e do `wyd-server`
> Dono: equipe do `wyd-db`
> Base: `docs/specs/estados/grant.md`; `migrations/0012_ops_delivery.md` §10 (`M25`); `docs/roadmap/WYDDB-018.md`
> Revisado em: 2026-12-02

**Estado:** aceito (2026-12-02); implementado em `crates/wyd-db/src/repo/delivery.rs`.

# `src/repo/delivery.rs` — dreno de `ops.delivery_queue`

## 1. Responsabilidade

Ler linhas `pending` em ordem de `id` com `FOR UPDATE SKIP LOCKED`, reivindicar, aplicar o efeito de
`grants` e fechar a linha. Cada linha roda em **uma transação curta**; duas instâncias do dreno não
pegam a mesma linha.

**Não é:** agendador, política de retry, expurgo de linha fechada ou enfileiramento.

## 2. API pública

```rust
pub struct DrainReport { pub applied: u32, pub failed: u32 }

pub async fn drain(pool: &sqlx::PgPool, limit: usize)
    -> Result<DrainReport, RepoError>;

pub async fn pending_count(pool: &sqlx::PgPool) -> Result<i64, RepoError>;
```

`limit` é quantas linhas **no máximo** o chamador quer tentar nesta passagem; o crate não fixa
frequência nem tamanho de lote (`WYDDB-018` deixa fora de escopo).

## 3. Sequência por linha

| Passo | Instrução | Efeito |
|---|---|---|
| 1 | `SELECT … WHERE status='pending' ORDER BY id FOR UPDATE SKIP LOCKED LIMIT 1` | reserva a linha |
| 2 | `UPDATE … status='claimed', claimed_at=now(), attempt_count+1` | marca antes do efeito |
| 3 | efeito de `grants` | item, ouro ou nível |
| 4a | sucesso: `status='applied', closed_at=now()` | `applied` |
| 4b | falha de regra: `status='failed', closed_at=now(), failure_reason` | `failed`, sem efeito parcial |
| 5 | `COMMIT` | marcação e efeito sobem juntos |

## 4. Invariantes

| Invariante | Prova |
|---|---|
| fila vazia devolve `0/0` | `fila_vazia_nao_falha` |
| linha pendente é aplicada e fechada | `drain_processa_pendente_e_reentrega_nao_duplica` |
| reentrega não reaplica | a segunda passagem não lê linha `applied` |
| falha de regra não marca `applied` e não grava efeito | `drain_falha_nao_marca_aplicado` |
| o dreno não escreve `portal` | nenhuma instrução cita o schema |
| o dreno não escreve `ops.idempotency_record` | `wyd_game` não tem privilégio; a chave é a da própria fila |

## 5. O que esta página não decide

- Frequência, tamanho de lote e retry.
- Recuperação de linha `claimed` órfã.
- Ordem de aplicação entre pedidos diferentes além da leitura por `id`.
- Expurgo (`M25`) e retenção.
