> Pergunta: "o que o `0036_portal_gateway.sql` dá de escrita ao `wyd_admin` no portal e no mercado?"
> Público: desenvolvimento do admin e do portal, segurança
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0036_portal_gateway.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0036` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0036_portal_gateway.sql` |
| Schema | `portal` e `ops` (sem objeto criado) |
| Posição | 36 de 38 (`V`) |
| Depende de | `0002` (`ops.audit_log`, `ops.login_attempt`), `0003` (`portal.person*`), `0024` (CMS), `0025` (segundo fator), `0028` (mercado), `0032` (views) |
| É dependência de | `0037` (o gateway precisa revogar consentimento vivo) |
| Tabelas criadas | 0 |
| Objetos criados | 0 — só `GRANT` |

## 2. O que o `up` concede

Decisões `G2`/`G4`: o `wyd-admin` passa a ser dono da conta do portal, do CMS, do painel e do mercado.

| Grupo | Privilégio |
|---|---|
| conta | `INSERT, UPDATE` em `portal.person`; `INSERT` em `portal.person_profile`; `SELECT, INSERT` em `portal.person_consent`; `SELECT, INSERT, UPDATE` em `portal.person_token`; `SELECT, UPDATE` em `portal.person_authenticator` |
| CMS | `INSERT, UPDATE` em `portal.news`, `portal.guide`, `portal.launcher_release` |
| views do painel | `SELECT` em `v_account`, `v_character`, `v_character_item`, `v_admin_stats`, `v_server_channel`, `v_account_wallet`, `v_account_ledger` |
| mercado | `SELECT, INSERT, UPDATE` em `market_wallet`, `market_listing`, `market_transaction`, `market_review`, `market_reputation`, `market_notification`, `market_dispute`; `SELECT, INSERT` em `market_ledger`; `SELECT` em `market_fee_rule`; `SELECT, INSERT` em `market_bid`; `UPDATE (status)` em `market_bid` |
| trilha | `SELECT, INSERT` em `ops.audit_log`; `INSERT` em `ops.login_attempt`; `SELECT` em `ops.config_revision` e `ops.config_change` |

- `UPDATE (status)` em `market_bid` é privilégio de coluna: o admin muda o estado do lance, não o valor.
- `person_consent` recebe `SELECT, INSERT`; o `UPDATE` de `revoked_at` vem em `0037`.
- Não há `DELETE` em nenhuma tabela deste arquivo.

## 3. O `down`

O `down` revoga todos os privilégios do `up`, na ordem inversa, inclusive `UPDATE (status)` de `market_bid`. Não derruba objeto.

## 4. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SET ROLE wyd_admin; INSERT INTO portal.person (...) VALUES (...);` → funciona.
2. `SET ROLE wyd_admin; DELETE FROM portal.person WHERE false;` → `42501`.
3. `SET ROLE wyd_admin; UPDATE portal.market_bid SET status = 'superado' WHERE false;` → funciona.
4. `SET ROLE wyd_admin; UPDATE portal.market_bid SET amount = 1 WHERE false;` → `42501`.
5. `SET ROLE wyd_admin; UPDATE portal.person_consent SET revoked_at = now() WHERE false;` → `42501` até `0037`.
6. Aplicar o `down` e repetir 1 → `42501`.

## 5. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Revogação de consentimento vivo | `0037_portal_consent_rotacao.sql` |
| Leitura pública do gateway | `0033_gateway_read_grants.sql` |
| Sessão do portal | `0035_sessao_portal.sql` |
| Regra de cada rota e cada transação | `wyd-admin` |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
