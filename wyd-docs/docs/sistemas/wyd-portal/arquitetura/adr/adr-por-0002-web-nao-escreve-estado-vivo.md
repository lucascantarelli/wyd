# ADR-POR-0002 — A web não escreve estado vivo (adoção de OW-6 e do P0 de economia do legado)

> Pergunta: \"por que o `wyd-portal` não pode escrever estado vivo, e como isso se verifica?\"
> Público: Arquitetura, `wyd-portal` e `wyd-server`
> Dono: equipe do `wyd-portal` (com aprovação de arquitetura e `wyd-server`)
> Base: OpenWYD OW-6; `deprecated/docs/arquitetura/adr/0015-inventario-autoritativo.md`; `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §5, §8 (P0-3), §9 (D-2); `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`
> Revisado em: 2026-12-07

**Estado:** proposto (2026-12-07) — aceito em 2026-12-06, opção "Proibir e usar fila". A proibição de escrita pelo portal está em vigor por privilégio e pelo provisionamento via `wyd-admin`; o dreno de `ops.delivery_queue`, parte da decisão, não foi implementado, então a decisão como um todo segue proposta (issue #406 aberta); **adota** o candidato OW-6 do OpenWYD e o P0 de economia do legado.
**Implementação:** [#406](https://github.com/lucascantarelli/wyd/issues/406)

**Verificação (2026-12-06, corrigida; caminhos atualizados em 2026-12-13):** `grep -n 'UPDATE game.server_channel' wyd-portal/src` = 0: o portal lê o canal e envia `PUT /channels/{group_id}/{channel}` ao `wyd-admin`, que atualiza `game.server_channel` e grava `ops.audit_log` na mesma transação com `FOR UPDATE`. Mas a afirmação de que "o portal não tem escrita em tabela de jogo" era falsa: o antigo módulo de conta fazia `INSERT` em `game.account` e `game.account_wallet` no cadastro, alcançável por `POST /api/conta/personagens`. O banco recusava essa escrita: `crates/wyd-db/migrations/0001_bootstrap.sql` concede `USAGE` em `game` a `wyd_game` e `wyd_read`, não a `wyd_portal`.

**Resolvido em 2026-12-06 (mesmo dia):** o `INSERT` direto saiu do BFF; o cadastro chama `POST /accounts` no `wyd-admin`, que grava conta e carteira com saldo zero como `wyd_admin` (`0036`). A medição que prova está na seção "Mecanismo escolhido". `grep -rn 'INSERT INTO game\.\|UPDATE game\.' wyd-portal/src --include='*.ts'` = 0 (2026-12-06), e o papel `wyd_portal` continua sem `USAGE` em `game`.

## Contexto

O OpenWYD fixa que a **web nunca escreve estado vivo**: a escrita passa por `delivery_queue` drenada pelo
`tmServer` (OW-6, `H`: leitura do `CLAUDE.md` do OpenWYD). O `deprecated` fechou o mesmo defeito com
`0015` (inventário autoritativo). A `0.1.0` tem o `wyd-portal` lendo o banco direto, e **nenhum contrato
proíbe a escrita de estado vivo** (`V`, 2026-12-05) — achado bloqueante do review completo (§9.1).

Medição (`V`, 2026-12-05):

| Fato | Medição |
|---|---|
| Contrato que proíbe escrita de estado vivo no portal | **nenhum** |
| Escrita direta em tabela de jogo no BFF | não auditada (lacuna aberta) |
| ADR de escrita no `wyd-portal` | **nenhum** (só `ADR-POR-0001`, leilão) |

## Decisão

A `0.1.0` **proíbe a escrita de estado vivo pelo `wyd-portal`**: sessão, personagem, inventário, saldo e
configuração de jogo só mudam por `ops.delivery_queue` (grant) ou por comando autorizado no `wyd-admin`
(canal do `ADR-ADM-0001`); o portal lê e solicita. **Provisionamento não é estado vivo:** o cadastro cria
`game.account` e `game.account_wallet` com saldo zero (`RF-POR-004`), mas quem grava é o `wyd-admin`, por
`POST /accounts` (§ "Mecanismo escolhido"); o `wyd-portal` não escreve em `game` — nem no cadastro. O
provisionamento não pode alterar saldo, item, nível ou sessão.

## Consequências

- **Positivas:** fecha o P0 de economia (duplicação de item, lost update).
- **Negativas/custos:** exigiu revisão de `wyd-portal/src/aplicacao` e teste de concorrência antes de código.
- **O que muda nos outros sistemas:** `wyd-server` ganha o ponto de drenagem; `wyd-admin` continua com
  canal de controle (`ADR-ADM-0001`). Nenhum contrato de fio muda até haver captura.

## Mecanismo escolhido (2026-12-06)

O provisionamento do `RF-POR-004` passa pelo **fio**: o portal autentica a pessoa e chama
`POST /accounts` no `wyd-admin`, com `X-Person-Id` e `Idempotency-Key`; o admin grava
`game.account` + `game.account_wallet` (`coin = 0`) + `ops.audit_log` na mesma transação, sob trava por
pessoa, como `wyd_admin`. A migration `0030_admin_conta.sql` concede ao `wyd_admin` apenas
`SELECT, INSERT` em `game.account` e `INSERT` em `game.account_wallet`. O `wyd_portal` continua sem
`USAGE` em `game`.

**Medição datada (2026-12-06, PostgreSQL 17, 36 migrations aplicadas):**

```bash
# 1. o BFF não escreve em tabela de jogo (grep datado)
grep -rn 'INSERT INTO game\.\|UPDATE game\.' wyd-portal/src --include='*.ts' | wc -l   # 0
# 2. a escrita autorizada está no admin
grep -n 'INSERT INTO game.account' crates/wyd-admin/src/banco/conta.rs
# 3. cadastro pelo HTTP com o papel wyd_portal (DATABASE_URL do portal)
curl -s -X POST http://127.0.0.1:3101/api/conta/personagens \
  -H 'content-type: application/json' -H "cookie: <sessão>" \
  -d '{"login":"prova.game","password":"senha-do-jogo-123","pin":"1234"}'
# → 201 {"account":{"id":"1","slot":1}}
# 4. a conta nasceu com saldo zero, auditada
# SELECT a.login, w.coin FROM game.account a JOIN game.account_wallet w ON w.account_id = a.id;
# → prova.game | 0
# SELECT action, actor_kind, actor_id, target FROM ops.audit_log WHERE action='admin.account.create';
# → admin.account.create | person | 2 | account:1
# 5. o portal continua sem alcançar game
# SET ROLE wyd_portal; INSERT INTO game.account (person_id, slot, login, password_hash) VALUES (…);
# → ERROR: permission denied for schema game
```

O teste `crates/wyd-admin/tests/sistema/conta.rs` repete os passos 3–5 contra PostgreSQL real, incluindo replay
de chave, teto de cinco contas e login repetido.

## Resolução da contradição (2026-12-07)

**O que contradizia o quê.** A §Decisão afirmava que o cadastro era "a única escrita do portal em
`game`" e que "o mecanismo que a executa está em aberto"; a §Como verificar mandava procurar um `INSERT`
do BFF. O código de 2026-12-06 já não tinha esse `INSERT`: o BFF chama `POST /accounts` no `wyd-admin`,
que grava conta, carteira e auditoria como `wyd_admin` (`0036`), e o papel `wyd_portal` não tem `USAGE`
em `game`. A prova de execução está na §Mecanismo escolhido (36 migrations; `SET ROLE wyd_portal`
recusado).

**O que foi decidido.** O texto do ADR estava errado e foi corrigido para descrever o código; nenhuma
linha de código mudou por causa desta resolução. A proibição em si está em vigor pelo privilégio, mas a
decisão completa — inclusive o dreno de `ops.delivery_queue` no `wyd-server` — não está implementada; por
isso o ADR segue `proposto` (2026-12-07), com a issue #406 aberta. O que saiu foi apenas a descrição
residual de um mecanismo que não existe mais.

**Verificação datada (2026-12-07):**

```bash
grep -rn 'INSERT INTO game\.\|UPDATE game\.' wyd-portal/src --include='*.ts' | wc -l   # 0
grep -rn 'INSERT INTO game.account' crates/wyd-admin/src           # conta.rs:182
grep -rn 'INSERT INTO game.account_wallet' crates/wyd-admin/src    # conta.rs:209
grep -rn '"/accounts"' wyd-portal/src                              # conta.ts:74
grep -n 'USAGE ON SCHEMA game' crates/wyd-db/migrations/0001_bootstrap.sql
# GRANT USAGE ON SCHEMA game TO wyd_game, wyd_read;   -- sem wyd_portal
```

**Estado:** a contradição textual está resolvida e o provisionamento é escrito pelo `wyd-admin`,
não pelo `wyd-portal`; a implementação do restante da decisão segue pendente na issue #406.

## O que falta para a decisão inteira (2026-12-07)

**Em vigor:** o `wyd-portal` não escreve em `game` (`grep -rn 'INSERT INTO game\.\|UPDATE game\.'
wyd-portal/src --include='*.ts' | wc -l` = 0), o provisionamento é do `wyd-admin` por `POST /accounts`
(`0036`) e `wyd_portal` não tem `USAGE` em `game` — `grep -n 'USAGE ON SCHEMA game'
crates/wyd-db/migrations/0001_bootstrap.sql` lista só `wyd_game` e `wyd_read`.

**Pendente:** o dreno de `ops.delivery_queue` pelo `wyd-server`. A decisão manda que grant e economia
passem pela fila, e o servidor ainda não tem persistência: `grep -R -nE 'sqlx|PgPool|DATABASE_URL'
crates/wyd-server/src | wc -l` = 0 (2026-12-07). Sem esse dreno a decisão não está inteira em vigor; é o
que mantém o ADR `proposto` e a issue #406 aberta.

## Perguntas abertas na pauta canônica (2026-12-06)

As alternativas descartadas ficam como perguntas de frescor em
`planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §Pauta de frescor:

- **`GRANT` mínimo ao `wyd_portal`** — exigiria reabrir a fronteira que `ddl-confirmado.md` §7 mede como
  fechada; o grep datado mostra que nenhum `INSERT`/`UPDATE` do BFF em `game` sobrevive no código.
- **Função `SECURITY DEFINER` no `wyd-db`** — grep datado de `SECURITY DEFINER` em `crates/wyd-db`: 0
  ocorrências; criar a função moveria autorização e auditoria para dentro do banco, fora do contrato C4.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Permitir escrita com autorização | é o risco de lost update que o legado fechou |
| Proibir só em produção | deixa o defeito em desenvolvimento |
| Manter como está e não registrar | deixa a economia sem dono |

## Como verificar

```bash
# 1. o BFF não escreve em `game`: 0 INSERT/UPDATE/DELETE (o cadastro chama o admin)
grep -rn 'UPDATE\|INSERT\|DELETE' wyd-portal/src 2>/dev/null | wc -l   # 0

# 2. a escrita de provisionamento está no admin
grep -n 'INSERT INTO game.account' crates/wyd-admin/src/banco/conta.rs

# 2. lacuna correspondente
grep -rn 'estado vivo\|delivery_queue\|web.*escreve' planejamento-0.1.0/wyd-portal/docs --include='*.md' | head
```

A proibição de escrita **viva** está em vigor pelo privilégio: `SET ROLE wyd_portal` não alcança `game`, e o
canal e o provisionamento são escritos pelo `wyd-admin`. O cadastro funciona no papel real pela rota
`POST /accounts`, medida em 2026-12-06 (seção "Mecanismo escolhido"). A decisão **completa** não está
implementada — o dreno de `ops.delivery_queue` falta e `crates/wyd-server/src` não tem `sqlx`/`PgPool`
(2026-12-07) —, por isso o estado é `proposto`.

```bash
# 3. o papel do portal não alcança game
grep -n 'USAGE ON SCHEMA game' crates/wyd-db/migrations/0001_bootstrap.sql
# espera-se: só wyd_game e wyd_read
```

## Referências

- OpenWYD OW-6 (web nunca escreve estado vivo; `delivery_queue`).
- `deprecated/docs/arquitetura/adr/0015-inventario-autoritativo.md` (nível 4, `H`).
- `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §5, §8 (P0-3), §9 (D-2).
- `ADR-POR-0001` (leilão BFF); `ADR-SRV-0002` (autoridade server-side).
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1.


## Fronteira demonstrável (2026-12-07)

Comandos executados no estado atual do repositório, com resultado literal:

```bash
$ grep -rn 'INSERT INTO game\.\|UPDATE game\.' wyd-portal/src --include='*.ts' | wc -l
0
$ grep -rn 'adminPostServico("/accounts"' wyd-portal/src
wyd-portal/src/aplicacao/caso_de_uso/conta.ts (o cadastro chama `POST /accounts`)
$ grep -rn 'INSERT INTO game.account' crates/wyd-admin/src
crates/wyd-admin/src/banco/conta.rs:182
$ grep -rn 'SECURITY DEFINER' crates/wyd-db/migrations | wc -l
0
```

O BFF do portal não tem escrita em `game.`; o cadastro chama `POST /accounts` do `wyd-admin`, e a
escrita de `game.account`/`game.account_wallet` mora no `wyd-admin` (`conta.rs:182`), sob o `GRANT`
de `0036`. O teste de integração `crates/wyd-admin/tests/sistema/conta.rs` prova o caminho autorizado contra
PostgreSQL, e `crates/wyd-db/tests/sistema/sistema_sessoes.rs::fronteira_por_papel` prova que
`wyd_portal` recebe `42501` ao tentar `INSERT INTO game.account`.

### Perguntas abertas da fronteira

| # | Pergunta | Alternativa descartada | Grep datado | Estado |
|---|---|---|---|---|
| `POR-F1` | Voltar a conceder `GRANT` mínimo de `INSERT` em `game.account`/`account_wallet` ao `wyd_portal` e apagar a rota de comando? | (a) manter o comando no admin; (b) conceder `INSERT` ao portal | `grep -rn 'INSERT INTO game\.\|UPDATE game\.' wyd-portal/src --include='*.ts' \| wc -l` = **0** (2026-12-07) | aberta; decisão do dono |
| `POR-F2` | Criar função `SECURITY DEFINER` no `wyd-db` para o cadastro, em vez do comando HTTP? | (a) comando no admin; (b) função `SECURITY DEFINER` | `grep -rn 'SECURITY DEFINER' crates/wyd-db/migrations \| wc -l` = **0** (2026-12-07) | aberta; decisão do dono |
