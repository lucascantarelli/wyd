> Pergunta: "por que o `0037_portal_consent_rotacao.sql` dá `UPDATE` de uma coluna ao `wyd_admin`?"
> Público: desenvolvimento do admin e do portal, segurança
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0037_portal_consent_rotacao.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0037` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0037_portal_consent_rotacao.sql` |
| Schema | `portal` (sem objeto criado) |
| Posição | 37 de 38 (`V`) |
| Depende de | `0003` (`portal.person_consent`, índice `ux_person_consent_vivo`) e `0036` (leitura e inserção do gateway) |
| É dependência de | a rotação de consentimento do gateway |
| Tabelas criadas | 0 |
| Objetos criados | 0 — só `GRANT` |

## 2. O que o `up` concede

```sql
GRANT UPDATE (revoked_at) ON portal.person_consent TO wyd_admin;
```

O índice `ux_person_consent_vivo` aceita **uma** linha viva por pessoa e tipo. Aceitar uma versão nova exige revogar a antiga, com `UPDATE` de `revoked_at`. `0036` só deu `SELECT` e `INSERT`.

O privilégio é de **uma coluna**. O admin não altera tipo, versão, data de aceite nem qualquer outro campo do consentimento.

## 3. O `down`

```sql
REVOKE UPDATE (revoked_at) ON portal.person_consent FROM wyd_admin;
```

O `SELECT`/`INSERT` de `0036` permanece.

## 4. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SET ROLE wyd_admin; UPDATE portal.person_consent SET revoked_at = now() WHERE false;` → funciona.
2. `SET ROLE wyd_admin; UPDATE portal.person_consent SET version = '9' WHERE false;` → `42501`.
3. `SELECT grantee, privilege_type, column_name FROM information_schema.column_privileges WHERE table_name = 'person_consent' AND grantee = 'wyd_admin';` → só `UPDATE` em `revoked_at`, mais os privilégios de tabela de `0036`.
4. Aplicar o `down` e repetir 1 → `42501`.

## 5. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Texto de cada versão de consentimento | `wyd-portal` |
| Quem pode aceitar pela pessoa | `wyd-admin` |
| Guarda do histórico aceito | `0003` (`portal.person_consent`) |
| Demais escritas do gateway | `0036_portal_gateway.sql` |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
