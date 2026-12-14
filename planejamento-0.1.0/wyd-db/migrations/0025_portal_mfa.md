> Pergunta: "o que o arquivo `0025_portal_mfa.sql` cria para o segundo fator, e como eu reverto?"
> Público: desenvolvimento do portal, segurança e arquitetura
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0025_portal_mfa.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0025` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0025_portal_mfa.sql` |
| Schema | `portal` (1 tabela) |
| Posição | 25 de 38 (`V`) |
| Depende de | `0003` (`portal.person`) e `0001` (`ops.fn_set_updated_at`) |
| É dependência de | `0036` (`GRANT SELECT, UPDATE` ao `wyd_admin`) |
| Tabelas criadas | 1 |
| Índices criados | 2 |
| Triggers criados | 1 |

## 2. O que o `up` cria

`portal.person_authenticator`: o segundo fator da pessoa.

| Coluna de controle | Papel |
|---|---|
| `kind` | mecanismo; só `totp` na 0.1.0 |
| `secret_encrypted` | segredo TOTP **cifrado** (BYTEA); hash não serve, o BFF precisa decifrar |
| `confirmed_at` | confirmação da inscrição; nulo = cadastro pendente, que não vale no login |
| `last_used_step` | último passo de 30 s aceito; repetir o passo é replay e o BFF recusa |
| `revoked_at` | revogação; revogar apaga o segredo |

Índices: `ux_person_authenticator_ativo` (único parcial: um autenticador ativo por pessoa e tipo) e `ix_person_authenticator_person` (lado filho da FK).

Trigger: `trg_person_authenticator_set_updated_at`.

## 3. Contratos que o arquivo fixa

- Segredo e revogação andam juntos: ativo tem segredo; revogado não guarda segredo morto.
- Segredo cifrado ocupa de 32 a 512 bytes (nonce + segredo + tag).
- `confirmed_at >= created_at`; `last_used_step` só existe depois da confirmação.
- `revoked_at >= created_at` e, se houve confirmação, `revoked_at >= confirmed_at`.
- Apagar a pessoa apaga os autenticadores (`ON DELETE CASCADE`).
- Revogado não bloqueia um novo cadastro do mesmo tipo.

## 4. O `down`

O `down` derruba a tabela. O segredo cifrado se perde; quem tiver o fator ativo precisa inscrever de novo.

## 5. Permissões

Nenhum `GRANT`/`REVOKE` aqui. Escrita do `wyd_portal` pelo default privilege de `0001`; o `wyd_admin` recebe `SELECT, UPDATE` em `0036`.

## 6. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SELECT count(*) FROM information_schema.tables WHERE table_schema = 'portal';` antes e depois: a diferença é 1.
2. `INSERT` com `revoked_at` nulo e `secret_encrypted` nulo → `23514`.
3. `INSERT` com `secret_encrypted` de 16 bytes → `23514`.
4. Dois autenticadores ativos para a mesma pessoa e `kind` → `23505`.
5. Um ativo e um revogado para a mesma pessoa → aceito.
6. `INSERT` com `last_used_step` e `confirmed_at` nulo → `23514`.

## 7. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Chave de cifra e rotação | ambiente do BFF; nunca no banco |
| Janela de tolerância do TOTP e recusa de replay | `wyd-admin` (o banco só guarda o último passo) |
| Códigos de recuperação | fora da 0.1.0; exigem decisão nova |
| Exigir segundo fator para staff | política de `wyd-admin` |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
