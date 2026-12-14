> Pergunta: "o que o arquivo `0018_content_overrides.sql` cria, quem pode escrever nele e como eu reverto?"
> Público: desenvolvimento, segurança e operação do portal
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0018_content_overrides.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0018` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0018_content_overrides.sql` |
| Schema | `content` (3 tabelas + 3 `GRANT`) |
| Posição | 18 de 38 (`V`) |
| Depende de | `0001` (schema), `0017` (`refine_rate`, `sanc_rate`, `combine_value`) |
| É dependência de | nada na série |
| Tabelas criadas | 3 |
| Índices criados | 0 (as PKs bastam) |
| Triggers criados | 0 (`updated_at` é coluna comum) |

O cabeçalho do `.sql` ainda diz `0018_content_overrides` (`V`, linha 1). Vale o nome do arquivo, `0018_content_overrides.sql`.

## 2. O que o `up` cria

Edição do staff sobre as regras base, uma tabela por família:

| Tabela | Substitui |
|---|---|
| `refine_rate_override` | a linha de `content.refine_rate` com o mesmo `(kind, step)` |
| `sanc_rate_override` | a linha de `content.sanc_rate` com o mesmo `(powder, refine_index)` |
| `combine_value_override` | a linha de `content.combine_value` com o mesmo `(family, key)` |

Regras de forma:

- Override sem linha base é impossível: as três FKs apontam para a tabela base com `ON DELETE CASCADE`.
- Apagar a linha de override é o reset para o valor da base; o `DELETE` concedido ao portal é essa operação.
- `combine_value_override` repete o `CHECK` de unidade única (`rate_bps` **ou** `coin`) porque a FK não restringe valor.
- A substituição é por linha inteira, não por coluna.

## 3. Permissões

O arquivo é o primeiro a dar escrita em `content`:

```sql
GRANT SELECT, INSERT, UPDATE, DELETE ON content.refine_rate_override TO wyd_portal;
GRANT SELECT, INSERT, UPDATE, DELETE ON content.sanc_rate_override TO wyd_portal;
GRANT SELECT, INSERT, UPDATE, DELETE ON content.combine_value_override TO wyd_portal;
```

`wyd_portal` é o único papel que edita configuração de jogo; as tabelas base continuam só com `SELECT` para ele. `wyd_game` e `wyd_read` continuam sem escrita.

## 4. O `down`

O `down` derruba as 3 tabelas em ordem inversa. Os `GRANT` morrem com as tabelas; nenhum `REVOKE` é necessário.

## 5. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SET ROLE wyd_portal; INSERT INTO content.refine_rate_override (kind, step, rate_bps) VALUES ('dust', 1, 5000);` → `INSERT 0 1`.
2. `SET ROLE wyd_portal; INSERT INTO content.refine_rate (kind, step, rate_bps) VALUES ('dust', 2, 5000);` → `42501` (a base não é editável).
3. `SET ROLE wyd_game; SELECT * FROM content.refine_rate_override;` → lê; `INSERT` → `42501`.
4. `INSERT` em `combine_value_override` com `rate_bps` e `coin` → `23514`.
5. Apagar a linha base: a linha de override correspondente cai junto (`ON DELETE CASCADE`).

## 6. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Quem, no portal, pode editar (papel de pessoa, permissão de tela) | `wyd-portal` e `wyd-admin`; o banco só vê `wyd_portal` |
| Histórico da edição (quem mudou o quê) | `ops.audit_log`/`ops.config_change`; não há trilha nesta tabela |
| Valores de origem | `0017_content_rules.sql`; o override é desvio, não base |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
