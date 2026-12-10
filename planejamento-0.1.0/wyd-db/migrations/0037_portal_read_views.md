> Pergunta: "como a home e o ranking públicos leem o jogo sem que o papel do portal toque no schema `game`?"
> Público: Desenvolvedor novo e quem opera o banco
> Dono: equipe do `wyd-db`
> Base: `planejamento-0.1.0/wyd-portal/armaria-e-mercado.md` §4; `crates/wyd-db/migrations/0029_views.sql`; `crates/wyd-db/migrations/0001_bootstrap.sql`
> Revisado em: 2026-12-08

**Estado:** aceito (2026-12-08)

Trigésimo sétimo arquivo da série. Não cria tabela: **duas views** em `portal`, sobre tabelas de `game`, e o
`GRANT` de leitura para `wyd_portal` e `wyd_read`.

!!! note "Decidido em 2026-12-08 (opção A do dono)"
    A home e o `/rankings` respondiam `500` com `permission denied for schema game`: o BFF do portal
    consultava `game.character`, `game.account` e `game.v_live_session` com o papel `wyd_portal`, que por
    contrato não tem `USAGE` em `game` (`P-17`; `0029` §10 mediu `42501` até na view). O dono escolheu a
    view em `portal` em vez de tirar os números da home ou abrir rota nova no `wyd-admin`.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0037` (próximo livre depois de `0036`) |
| Arquivo | `crates/wyd-db/migrations/0037_portal_read_views.sql` |
| Schema | views em `portal`, leitura de `game` |
| Posição | 37 de 37 |
| Depende de | `0001` (schemas e default privileges), `0003` (`game.account`), `0006` (`game.character`), `0010` (`game.guild`), `0029` (`game.v_live_session`) |
| É dependência de | nenhuma migration; o BFF do `wyd-portal` lê as duas views (o `0038` fecha as outras leituras de `game`) |
| Tabelas criadas | 0 |
| Objetos criados | 2 views, 2 `GRANT` |
| `SCHEMA_VERSION` | **não muda** |

## 2. Por que view em `portal` e não `SELECT` em `game`

Uma view executa com os direitos do **dono** (`wyd_migrator`), não do chamador. O `wyd_portal` recebe
`SELECT` na view e continua sem `USAGE` em `game` — é exatamente a regra de `armaria-e-mercado.md` §4:
"o portal não escreve em `game`; nem a leitura é conexão direta do BFF".

| Alternativa | Por que não |
|---|---|
| conceder `USAGE` em `game` ao `wyd_portal` | quebra `P-17` e o check do CI que exige `has_schema_privilege('wyd_portal','game','USAGE') = false` |
| rota de leitura no `wyd-admin` | a home passaria a depender do admin para renderizar; o admin é o papel de **escrita** de custódia, não de leitura pública |
| tirar os números da home | perde `RF-POR-005` (home com `0` e hora da medição) e o painel de estado do servidor |
| `SECURITY DEFINER` numa função | função exige controle de `search_path` e superfície maior que a de uma view de colunas fixas |

## 3. O que as views expõem

| View | Colunas | De onde |
|---|---|---|
| `portal.v_home_stats` | `characters`, `accounts`, `online` (`int`) | contagens em `game.character` (não apagados), `game.account` (`status = 'active'`) e `game.v_live_session` |
| `portal.v_ranking` | `id`, `name`, `class`, `level`, `exp`, `guild_name` | `game.character` com `LEFT JOIN` em `game.guild_member` e `game.guild`; `WHERE deleted_at IS NULL` |

Nenhuma coluna sensível passa: sem e-mail, IP, id de conta ou tabela interna do jogo. A ordenação e o
`LIMIT` ficam na consulta do BFF, então a view não fixa tamanho de página.

`GRANT SELECT` vai para `wyd_portal` (BFF) e `wyd_read` (relatório), os mesmos dois papéis que já leem
`portal`.

## 4. Invariantes

| Invariante | Consequência |
|---|---|
| `wyd_portal` não tem `USAGE` em `game` | o check do job `portal` do CI continua verde; nenhuma view dá grant de schema |
| as views são de leitura | nenhum `INSERT`/`UPDATE`/`DELETE` nelas, e o `down` só tem `DROP VIEW` |
| `exp` continua `bigint` | o BFF já tipa o campo como `string`; a view não converte precisão |
| `deleted_at IS NULL` nas duas | personagem apagado não conta nem aparece no ranking |

## 5. Prova

- `make db-init` aplica a série e o portal responde `200` em `/` e `/rankings` contra PostgreSQL 17
  migrado (medido em 2026-12-08, PR que fechou este defeito).
- `psql` como `wyd_admin`: `has_schema_privilege('wyd_portal','game','USAGE')` continua `f` e
  `has_table_privilege('wyd_portal','portal.v_home_stats','SELECT')` passa a `t`.
- `crates/wyd-db/tests/contrato/contrato_migrations.rs` valida a forma do `down` e a contiguidade da série;
  o ciclo `up → down → up` é exercitado por `reversibilidade_pg`.

## 6. O que esta página não decide

- Não decide cache nem intervalo de atualização da estatística: cada render consulta a view.
- Não decide ranking por temporada, classe ou guilda; a view devolve as colunas e o BFF ordena.
- Não consolida `0029`; a troca de série decide se as views de `game` e de `portal` se juntam.
