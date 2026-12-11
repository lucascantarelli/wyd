> Pergunta: "por que o `wyd-admin` ganha `INSERT` em `game.account` e quem pode chamar a rota que usa esse grant?"
> Público: Desenvolvedor novo e quem opera o banco
> Dono: equipe do `wyd-db` (com `wyd-admin` e `wyd-portal`)
> Base: `ADR-POR-0002`; `crates/wyd-admin/src/acoes/conta.rs`; `crates/wyd-db/migrations/0032_admin_grants.sql`; `docs/roadmap/WYDPOR-004.md`
> Revisado em: 2026-12-06

**Estado:** aceito (2026-12-06) — emenda de `GRANT` que fecha o provisionamento do `RF-POR-004` sem abrir `game` ao `wyd_portal`.

Trigésimo sexto arquivo da série. Não cria tabela: estende ao `wyd_admin` a escrita de provisionamento
que o cadastro do portal precisa, e só ela.

!!! note "Decidido em 2026-12-06 (opção wire-first)"
    O `ADR-POR-0002` proíbe escrita de estado vivo pelo portal e deixou o mecanismo do provisionamento em
    aberto. A decisão foi comando autorizado no `wyd-admin` (`POST /accounts`), com o `wyd_portal` sem
    `USAGE` em `game`; este arquivo concede ao `wyd_admin` apenas `SELECT`/`INSERT` em `game.account` e
    `INSERT` em `game.account_wallet`.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0036` (próximo livre depois de `0035`) |
| Arquivo | `crates/wyd-db/migrations/0036_admin_conta.sql` |
| Schema | `game` |
| Posição | 36 de 36 |
| Depende de | `0001` (schemas), `0005` (`game.account`, `game.account_wallet`), `0032` (`GRANT`s do `wyd_admin`) |
| É dependência de | `0037` em diante, se a série continuar; nenhuma view a lê |
| Tabelas criadas | 0 |
| Objetos criados | 3 `GRANT` (1 `SELECT`, 2 `INSERT`) |
| `SCHEMA_VERSION` | **não muda**: continua `53` até a troca de série |

## 2. Por que `GRANT` em vez de `SECURITY DEFINER`

| Alternativa | Por que não |
|---|---|
| `GRANT` ao `wyd_portal` | abre a fronteira que o teste de `ddl-confirmado.md` §7 mede como fechada; qualquer rota do BFF passaria a escrever conta |
| função `SECURITY DEFINER` em `game` | cria caminho privilegiado sem ator explícito; a autorização e a auditoria ficariam dentro do banco, fora do contrato C4 |
| comando no `wyd-admin` com `GRANT` só nele | é o escolhido: o ator vem no fio (`X-Person-Id`), a auditoria é `ops.audit_log`, e o portal continua sem `USAGE` em `game` |

O `wyd_admin` já escreve estado de jogo por comando (`0032`: moderação, carteira, canal); este arquivo
segue o mesmo padrão, restrito a `INSERT` de conta e carteira — sem `UPDATE`, sem `DELETE`, sem
`TRUNCATE`.

## 3. DDL

```sql
-- migrate:up
GRANT SELECT, INSERT ON game.account TO wyd_admin;
GRANT INSERT ON game.account_wallet TO wyd_admin;

-- migrate:down
REVOKE INSERT ON game.account_wallet FROM wyd_admin;
REVOKE SELECT, INSERT ON game.account FROM wyd_admin;
```

O `down` revoga só o que este arquivo concedeu; os `GRANT`s de `0032` (leitura de conta e
`SELECT`/`UPDATE` de carteira) continuam valendo.

## 4. Invariantes

| Invariante | Consequência |
|---|---|
| `wyd_portal` continua sem `USAGE` em `game` | `INSERT INTO game.account` direto como portal segue `42501 permission denied for schema game` |
| a conta e a carteira nascem na mesma transação do `wyd-admin` | não existe conta sem carteira nem carteira órfã |
| a carteira nasce com `coin = 0` | provisionamento não cria saldo; saldo só muda por `admin.wallet.adjust` |
| a rota exige `Idempotency-Key` e `X-Person-Id` | repetição não duplica conta; o corpo não escolhe a pessoa |
| cinco contas por pessoa, contando `status <> 'closed'` | a sexta recebe `409 ADM_ACCOUNT_LIMIT`; conta fechada devolve a vaga |

## 5. Prova

- `crates/wyd-admin/tests/sistema/conta.rs` — criação com carteira zero e auditoria, replay de chave, teto de
  cinco, login repetido e a fronteira `SET ROLE wyd_portal` → `42501`, em PostgreSQL 17.
- `crates/wyd-db/tests/contrato/contrato_migrations.rs` valida a forma do `down` e a contiguidade.
- Ciclo `up → down → up` do arquivo é exercitado por `reversibilidade_pg` sobre a série viva.
- Mediç��o manual (2026-12-06): `POST /api/conta/personagens` com `DATABASE_URL` do papel `wyd_portal`
  devolve `201` e a conta aparece em `game.account` com `coin = 0`; o mesmo `INSERT` direto como
  `wyd_portal` devolve `permission denied for schema game`.

## 6. O que esta página não decide

- Não decide saldo inicial além de zero, bônus de cadastro nem item de boas-vindas.
- Não decide exclusão nem transferência de conta (`A17` fechada: conta não é transferível).
- Não muda o contrato público de `wyd-admin` além de acrescentar `POST /accounts`.
