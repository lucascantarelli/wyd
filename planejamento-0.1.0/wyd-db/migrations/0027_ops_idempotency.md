> Pergunta: "o que o arquivo `0027_ops_idempotency.sql` cria, como a chave de idempotência funciona e como eu reverto?"
> Público: desenvolvimento do admin, arquitetura e segurança
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0027_ops_idempotency.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0027` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0027_ops_idempotency.sql` |
| Schema | `ops` (1 tabela) |
| Posição | 27 de 38 (`V`) |
| Depende de | `0001` (schema `ops`) |
| É dependência de | nada na série |
| Tabelas criadas | 1 |
| Índices criados | 1 |
| Triggers criados | 0 |

O cabeçalho do `.sql` ainda diz `0027_ops_idempotency` (`V`, linha 1). Vale o nome do arquivo, `0027_ops_idempotency.sql`.

## 2. O que o `up` cria

`ops.idempotency_record`: registro durável da chave de idempotência das rotas `POST` e `PUT` do `wyd-admin`.

| Coluna | Papel |
|---|---|
| `caller`, `method`, `route`, `key` | a chave primária: quem chamou, o método, a rota e a chave do cliente |
| `body_sha256` | impressão do corpo da requisição |
| `state` | `in_progress`, `completed` ou `failed` |
| `status_code`, `response_body` | resposta guardada, quando concluído |
| `audit_id` | liga o registro à trilha de auditoria |
| `closed_at` | fechamento; nulo enquanto a requisição está em andamento |

Índice: `ix_idempotency_record_criado` em `created_at`.

## 3. Contratos que o arquivo fixa

- `method` só aceita `POST` ou `PUT`.
- `key` segue `^[A-Za-z0-9_-]{16,64}$`; `body_sha256` tem 64 hexadecimais.
- `completed` exige `status_code` e `response_body`; fora de `completed`, os dois são nulos.
- `in_progress` é exatamente a linha com `closed_at` nulo.
- **Não há FK** para `ops.audit_log`: como o ator da auditoria, o registro sobrevive ao alvo e não bloqueia escrita.
- A chave completa é `(caller, method, route, key)`: a mesma chave em rota diferente é outro registro.

## 4. O `down`

O `down` derruba a tabela e o registro de idempotência se perde: uma repetição depois do `down` executa de novo.

## 5. Permissões

```sql
GRANT SELECT, INSERT, UPDATE ON ops.idempotency_record TO wyd_admin;
```

Sem `DELETE`: registro fechado não é apagado pela aplicação. O expurgo, se houver, é operação de retenção.

## 6. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SELECT count(*) FROM information_schema.tables WHERE table_schema = 'ops';` antes e depois: a diferença é 1.
2. Repetir a mesma chave `(caller, method, route, key)` → `23505`.
3. `INSERT` com `state = 'completed'` e `status_code` nulo → `23514`.
4. `INSERT` com `state = 'in_progress'` e `closed_at` preenchido → `23514`.
5. `SET ROLE wyd_admin; DELETE FROM ops.idempotency_record WHERE false;` → `42501`.

## 7. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Comparação do corpo na repetição | `wyd-admin`; o banco guarda a impressão |
| Tempo de guarda do registro | decisão de retenção, hoje pendente |
| Corpo de resposta aceitável | contrato da rota em `wyd-admin` |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
