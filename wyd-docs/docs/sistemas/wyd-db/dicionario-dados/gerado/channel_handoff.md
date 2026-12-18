> Pergunta: "o que `game.channel_handoff` guarda e por que o token de troca de canal não pode ser reutilizado?"
> Público: Desenvolvedor do `wyd-db` e do `wyd-server`
> Dono: equipe do wyd-db

**Estado:** proposto.

## Papel

Consumo durável do token de troca de canal (`/srv`): o digest SHA-256 do token é a chave primária; a linha sobrevive ao reinício do processo destino e barra replay dentro da validade de 120 s. O consumo e a abertura da sessão acontecem na mesma transação (`Operacao::OpenSessionWithHandoff`); qualquer falha desfaz os dois.

## Colunas

| Coluna | Tipo | Nulo | Default | Observação |
|---|---|---|---|---|
| `token_digest` | `BYTEA` | não | — | PK; SHA-256 do token (32 B) |
| `group_id` | `SMALLINT` | não | — | grupo do canal |
| `channel` | `SMALLINT` | não | — | canal de destino (1–10) |
| `expires_at` | `BIGINT` | não | — | expiração do token em segundos Unix |
| `consumed_at` | `TIMESTAMPTZ` | não | `now()` | instante do consumo |

## Chave primária

`pk_channel_handoff (token_digest)` — o `INSERT ... ON CONFLICT DO NOTHING` decide o uso único de forma atômica.

## FKs de saída e de entrada

Nenhuma: o registro é de auditoria/consumo e não prende a linha do canal ou da conta.

## Unicidade

A própria PK garante um único consumo por digest.

## `CHECK`s

| Constraint | Recusa |
|---|---|
| `ck_channel_handoff_digest` | digest fora de 32 B |
| `ck_channel_handoff_grupo` | grupo fora de 0–9 |
| `ck_channel_handoff_canal` | canal fora de 1–10 |
| `ck_channel_handoff_expira` | expiração não positiva |

## Índices

| Índice | Consulta que justifica |
|---|---|
| `ix_channel_handoff_expira (expires_at)` | limpeza de tokens expirados há mais de 1 dia |

## Papéis

- **Escreve:** `wyd_game`.
- **Lê:** `wyd_game`.
- **Não lê:** `wyd_read` direto, `wyd_portal` direto.
- **Administra:** `wyd_migrator`.

## Migration

Forma (dona): `migrations/0039_channel_handoff.md` — arquivo `0039_channel_handoff.sql`.
