> Pergunta: "o que o `0035_sessao_portal.sql` concede ao `wyd_admin` para a sessão do portal e como eu reverto?"
> Público: desenvolvimento do admin e do portal, segurança
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0035_sessao_portal.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0035` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0035_sessao_portal.sql` |
| Schema | `portal` (sem objeto criado) |
| Posição | 35 de 38 (`V`) |
| Depende de | `0003` (`portal.person`, `portal.person_profile`, `portal.person_session`) |
| É dependência de | `POST`, `GET` e `DELETE /portal-sessions` do `wyd-admin` |
| Tabelas criadas | 0 |
| Objetos criados | 0 — só `GRANT` |

## 2. O que o `up` concede

```sql
GRANT SELECT ON portal.person, portal.person_profile TO wyd_admin;
GRANT SELECT, INSERT, UPDATE ON portal.person_session TO wyd_admin;
```

Decisão `G3`: a sessão revogável deixa de ser SQL do BFF e passa a rodar no `wyd-admin`. Para devolver a sessão viva, ele lê a pessoa e o perfil; escreve **só** `portal.person_session` (criação, `last_seen_at` e `revoked_at`).

- Nenhuma outra tabela de `portal` ganha escrita neste arquivo.
- `DELETE` não é concedido: revogar sessão é `UPDATE` de `revoked_at`.

## 3. O `down`

O `down` revoga os três privilégios, na ordem inversa. Não há objeto a derrubar.

## 4. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SET ROLE wyd_admin; SELECT id FROM portal.person LIMIT 1;` → funciona.
2. `SET ROLE wyd_admin; INSERT INTO portal.person_session (...) VALUES (...);` → `INSERT 0 1`.
3. `SET ROLE wyd_admin; UPDATE portal.person_session SET revoked_at = now();` → funciona.
4. `SET ROLE wyd_admin; DELETE FROM portal.person_session WHERE false;` → `42501`.
5. `SET ROLE wyd_admin; UPDATE portal.person SET status = 'active';` → `42501` até `0036`.
6. Aplicar o `down` e repetir 1 → `42501`.

## 5. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Escrita de pessoa e perfil | `0036_portal_gateway.sql` |
| Formato do token e validade da sessão | `wyd-admin` |
| Revogar todas as sessões de uma pessoa | operação do admin; o banco não tem rotina |
| Expurgo de sessão revogada | decisão de retenção |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
