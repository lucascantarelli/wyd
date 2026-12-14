# Plano da série de migrations 0.1.0 — do zero

> **Estado: série materializada, aplicada e é a única.** Os **38 arquivos** estão em
> `crates/wyd-db/migrations/` e a cadeia aplica do zero em PostgreSQL 17 (`0001`–`0037`, 109 tabelas,
> `down` volta a zero). A série herdada saiu na troca; os **7 seeds** vivem em
> `crates/wyd-db/seeds/`, fora da série. O `db-init` aplica **três** deles (`conteudo.sql`,
> `dev.sql`, `staff.sql`) só com `WYD_DB_SEED=1`; `admin`, `mercado`, `personagens` e `portal`
> são stubs vazios, sem `INSERT`.
>
> **Assina:** `padrao-banco.md` (schemas, nomes, tipos, constraints, roles, migrations).
> **Substitui como fonte da série:** `09-banco-novo-serie-0001.md` (31 arquivos, 66 tabelas novas) e a
> lista de 50 arquivos que vivia em `rascunho-accounts.md` §11 — seção removida em 2026-11-17, quando
> o rascunho foi reduzido a histórico de requisitos.
> **Medido em 2026-11-17 (série herdada, histórica):** 53 migrations, 87 tabelas, 625 colunas.

Números deste plano são **medidos na série materializada** (`V`, 2026-12-14): **38 arquivos `NNNN_*.sql`
(0001–0037), 109 tabelas e 7 seeds**. Os 109 `CREATE TABLE` são contados por
`grep -h 'CREATE TABLE' crates/wyd-db/migrations/*.sql | wc -l`; os seeds são 7 arquivos em
`crates/wyd-db/seeds/`, sem marcador `migrate:up`/`migrate:down` e sem linha na série.
Aplicação limpa de 2026-12-13: `migrate: 37 aplicada(s), 0 pulada(s)` e 0 tabela ao fim do `down`.

A numeração desta página é a da **B3** (33 arquivos sem seed) mais a cauda `0034`–`0038`
(`0034_custodia_listing_ref`, `0035_sessao_portal`, `0036_portal_gateway` e
`0037_portal_consent_rotacao`). O plano guarda a origem e a ordem; o DDL de cada arquivo vive em
`ddl-confirmado.md` e na página `migrations/NNNN_*.md`, que são o dono do detalhe.

---

## 1. Pré-requisitos: as ferramentas hoje recusam este desenho

O padrão usa schema qualificado, `INET` e views. As ferramentas atuais **não conhecem** nenhum dos
três, e falham em silêncio ou com erro obscuro.

> **Decisão de 2026-11-17 (dono): o PR de ferramentas está fora desta rodada.** Nenhum arquivo de
> `tools/` é alterado e as ferramentas não são adotadas por enquanto. A série é escrita à mão contra
> `padrao-banco.md`, e os gates de §7 viram **conferência manual** até o PR ser autorizado. §1.3 não
> some: vira o critério do dia em que ele for liberado.
>
> **Decisão de 2026-11-20 (dono): o PR de ferramentas está liberado** — as mudanças de §1.1 são o
> escopo dele. **Ferramenta não é pré-requisito do DDL** (corrigido em 2026-11-21): a série é escrita e
> conferida à mão, como já era desde 2026-11-17, e a ordem de aplicação é `provision render` →
> `provision apply` → `0001`…`0034` → catálogo → gates. O PR de ferramentas, quando autorizado, entra
> antes do **catálogo**; nenhum arquivo `.sql` espera por ele.
>
> **Decisão de 2026-11-21 (dono): não há gerador de seed.** Os sete arquivos de seed são escritos à
> mão, como qualquer outra migration, quando o dado de origem estiver conferido; gerar arquivo não é
> pré-requisito do planejamento nem da série. Ferramenta ou gerador novo, inclusive dentro de
> `tools/content/`, só entra com aprovação explícita e pedido próprio — nenhum está previsto nesta
> rodada (`migrations-checklist.md` §3). A ordem de 2026-11-20 continua valendo para o resto.
>
> **Decisão de 2026-11-21 (dono): o lote `0030` permanece aprovado e não há lote novo.** As quatro
> tabelas de conteúdo do portal (`portal.news`, `banner`, `guide` e `launcher_release`) ficam como
> estão: o DDL é o de `ddl-confirmado.md` §5.15, a página é `migrations/0024_portal_content.md` e o
> lote conta como `concluída` no checklist. Reabrir o desenho exigiria proposta de revisão própria com
> o delta nomeado, que não foi pedida. Naquela data a série continuava em **31 arquivos e 97 tabelas**;
> o `0032` nasceu depois, com a decisão `M27` (2026-11-21), e não cria tabela.
>
> **Decisão de 2026-11-22 (dono): dois lotes novos, `0033` e `0034`.** `M30` fechou `LAC-ADM-02` e
> `LAC-ADM-06` com `ops.idempotency_record` (uma tabela) e `M31` fechou `LAC-ADM-07` com o mercado
> (onze tabelas). A recusa de 2026-11-21 valia para aquela rodada e não bloqueia decisão posterior com
> delta nomeado — foi o que estes dois lotes trouxeram.

| Arquivo | O que muda | Por quê |
|---|---|---|
| `tools/content/banco-parse.mjs` | regex de `CREATE TABLE`, `REFERENCES`, `CREATE INDEX … ON` aceitando `schema.tabela`; `TIPOS` com `INET` e `NUMERIC(p,s)`; captura de `CREATE VIEW`/`CREATE TRIGGER` | hoje `CREATE TABLE game.account (` **não casa** e a tabela desaparece do catálogo sem erro |
| `tools/content/check-migrations.mjs` | mesmas regexes; `DROP TABLE` qualificado; contagens documentadas lidas de `banco-fontes.mjs` (hoje `{ migrations: 53, tables: 87 }` fixo); gates novos: constraint sem nome, tipo proibido (`serial`, `timestamp`, `money`, `varchar`) | sem isso a série nova reprova por contagem e o gate não pega o que o padrão proíbe |
| `tools/content/pg.mjs` + `migrate-cycle.mjs` | `resetSchema` derrubando **todos** os schemas de app; contagens por `table_schema <> 'pg_catalog'`; `afterDown = 0` somando schemas; `search_path` explícito | hoje reset e contagem são `public`-only: `down` deixaria tabela em `game` e o teste passaria |
| `crates/wyd-db/tests/contrato_catalogo.rs` (planejado) | nomes qualificados; contagem de arquivos da série; regra "seed só em tabela já criada" com schema | é o gate doc ↔ SQL |
| `tools/content/banco-fontes.mjs` + `gen-catalogo-banco.mjs` | campo `schema` por tabela; seções de view/função/trigger/role | o catálogo gerado é contrato de leitura humana |
| `tools/content/verify-schema.mjs` | `information_schema` por schema; coluna `schema` no relatório | prova banco real ↔ documento |
| `docker-compose.yml` / bootstrap | `db/roles.sql` gerado por `provision render` e aplicado por `provision apply` antes das migrations; conexões com role própria | permissão é o que faz a fronteira valer, e o arquivo não é escrito à mão |

**Ordem:** `provision render` (gera `db/roles.sql`) → `provision apply` → `0001` → … → `0034` →
catálogo → gates. As ferramentas de §1.1 não entram nessa fila: são conferência automatizada do que já
existe e só rodam se o PR for autorizado — até lá, os gates de §7 são conferência manual.

### 1.1 O que muda em cada arquivo, concretamente

**`tools/content/banco-parse.mjs`** — hoje o casamento é ancorado em nome simples:

```js
/^CREATE TABLE ([a-z_][a-z0-9_]*) \($/gm
/REFERENCES\s+([a-z_]+)/
/CREATE (UNIQUE )?INDEX ([a-z_]…)\s+ON\s+([a-z_]…)/
```

`CREATE TABLE game.account (` **não casa**: a tabela some do catálogo (e o índice dela depois falha
com "tabela inexistente", erro no lugar errado). Mudanças:

- **Nome qualificado** em `CREATE TABLE`, `REFERENCES` e `ON` de índice: `([a-z_][a-z0-9_]*\.)?[a-z_][a-z0-9_]*`.
  Cada tabela passa a guardar `schema` e `nome`, e a chave do modelo vira **`schema.tabela`** — o
  mesmo nome em dois schemas é legal agora e precisa deixar de ser colisão.
- **Tipos**: `INET: 'inet'` em `TIPOS` (o padrão exige `INET`, P-10) e normalização de `NUMERIC(p,s)`
  para `numeric` — hoje qualquer precisão explícita estoura `tipo SQL não mapeado`.
- **Views e triggers**: nenhum dos dois é lido hoje. `CREATE VIEW schema.v_x` e
  `CREATE TRIGGER trg_x … ON schema.tabela` entram no modelo, porque §7 do padrão os declara e o
  catálogo tem de publicá-los.
- **Função**: `CREATE FUNCTION (schema\.)?fn_x`.
- **Gate de constraint anônima**: elemento do corpo que casa `^(PRIMARY KEY|UNIQUE|CHECK|FOREIGN KEY)`
  mas não começa com `CONSTRAINT nome` reprova (P-13). Hoje passa em silêncio e vira nome truncado
  pelo Postgres.

**`tools/content/check-migrations.mjs`** — mesmas regexes qualificadas em `CREATE TABLE`, `DROP TABLE`
e `REFERENCES`; `DOCUMENTED` deixa de ser `{ migrations: 53, tables: 87 }` fixo e é lido de
`banco-fontes.mjs` (uma fonte só, por série). Gates novos: constraint anônima (acima), tipo proibido
em posição de coluna (`serial`, `bigserial`, `timestamp` sem fuso, `time`, `money`, `varchar`, `enum`)
e todo `INSERT` em arquivo sem `_seed_` no nome.

**`tools/content/pg.mjs` + `migrate-cycle.mjs`** — hoje o reset é `DROP SCHEMA public CASCADE` e a
contagem é `table_schema = 'public'`. Com 4 schemas isso dá **falso verde**: o `down` deixa tabela em
`game` e o ciclo passa. Mudanças:

- `resetSchema` derruba **todo** schema de app (`content`, `game`, `portal`, `ops`) e recria `public`
  vazio — via `pg_namespace`, nunca lista escrita à mão.
- `afterDown` soma `information_schema.tables` de **todos** os schemas de app (base table **e** view).
- antes de cada `up`/`down`, o ciclo conecta **como** `wyd_migrator` (DSN própria; `SET ROLE` não
  serve, porque o preflight do runner recusa outro papel — `src/migrate/spec.md` §7): o efeito de
  `ALTER DEFAULT PRIVILEGES` depende de quem cria o objeto (`ddl-confirmado.md` §3). Sem isso os
  `GRANT` de `0001` não pegam nada e o teste de fronteira falha por motivo errado.
- `db/roles.sql` é gerado por `provision render` e chega ao cluster por `provision apply`, fora da
  série e fora do ciclo `up`/`down` (papel é do cluster, não vai no dump): não é executado à mão nem
  montado em `/docker-entrypoint-initdb.d/`.
- a consulta de contagens sai do código: cada série traz seu `contagens.sql` (a herdada usa as 20
  linhas de hoje; a nova usa `content.item_catalog`, `content.npc_template`… com nome qualificado).

**`crates/wyd-db/src/migrate/`** — o runner é desenho novo, não herdado: o formato do arquivo, a leitura
do diretório e a validação da série estão em `src/migrate/spec.md` §2, onde quem lê o disco é a porta
`Source` (adapter de filesystem lista `*.sql`; a ordenação e a contiguidade são do `set` puro). A
instalação aponta a série por `WYD_MIGRATIONS_DIR` (`src/migrate/spec.md` §9) e a conexão vem de
`WYD_DB_URL_MIGRATOR`. Duas consequências para as ferramentas, ambas com dono no desenho: (a) **toda
instrução da série é qualificada**, e o runner executa cada arquivo sob a regra de `search_path` de
`src/migrate/spec.md` §6; (b) o ledger é criado pelo runner **antes** de `0001` — nome, forma e
leitura são de `src/migrate/spec.md` §3, a localização em `public` é a exceção declarada em
`ddl-confirmado.md` §3, e o privilégio de `wyd_migrator` ali é de ambiente, do provisionamento
(`src/provision/spec.md` §4). Ledger é do runner, não do domínio.

**`crates/wyd-db/tests/contrato/{catalogo,migrations}.rs`** — leem `crates/wyd-db/migrations` fixo e
casam por nome simples; passam a ler `WYD_MIGRATIONS_DIR`, que **definem** para `crates/wyd-db/migrations`
— sem default próprio: o default de `/migrations` é do binário (`src/provision/spec.md` §3) — e casar por
`schema.tabela`. O gate doc ↔ SQL continua exigindo que toda tabela do SQL esteja no catálogo e vice-versa.

**`tools/content/banco-fontes.mjs` + `gen-catalogo-banco.mjs` + `verify-schema.mjs`** — campo `schema`
por tabela, seções de view/função/trigger/papel, e `banco-catalogo.md` com a coluna `schema`; o
`verify-schema` passa a comparar por `(schema, tabela)` em vez de nome solto.

**`docker-compose.yml`** — `db/roles.sql` gerado por `provision render` e aplicado por
`provision apply` antes das migrations (o entrypoint do Postgres só roda com `PGDATA` vazio, então não
provisiona) e **uma conexão por serviço**: cada serviço recebe a DSN do seu papel, e nenhum lê
`DATABASE_URL` — variáveis, leitor e a ausência de default estão em `src/provision/spec.md` §3
(decisão `M24`).

**Fixture do PR**: `crates/wyd-db/tests/contrato/fixtures/serie-schema/` com 2 arquivos mínimos
(`0001` cria os 4 schemas e `game.account`; `0002` cria `content.item_kind` + uma view) e o par
negativo (`0003` com constraint anônima, `timestamp` e `varchar`). O teste prova três coisas: o parser
**vê** `game.account`, o gate **reprova** os três vícios, e a série real (53 arquivos) continua com o
mesmo resultado de antes do PR.

### 1.2 Uma série só (a troca foi feita)

| Série | Onde | Estado |
|---|---|---|
| 0.1.0 | `crates/wyd-db/migrations/` | **viva**: `0001`–`0037`, 109 tabelas, aplicada do zero em 2026-12-13 |
| seeds | `crates/wyd-db/seeds/` | **fora da série**: 7 arquivos, sem `migrate:up`/`migrate:down`; o `db-init` aplica `conteudo.sql`, `dev.sql` e `staff.sql` só com `WYD_DB_SEED=1`, e `admin`, `mercado`, `personagens` e `portal` são stubs vazios |

A série herdada de 53 arquivos saiu na troca (`B3`); o histórico do git é o rollback dela. Não há mais
branch `serie-0.1.0` nem contagem `{ migrations: 53, tables: 87 }` cravada em ferramenta: o contrato
`contrato_migrations` espera **37** arquivos e o `runner_pg` aplica os 37.

### 1.3 Critério de pronto do PR de ferramentas

1. `node tools/content/check-migrations.mjs` na série herdada: `53 | 87`, os mesmos problemas de hoje
   (nenhum), zero regressão.
2. `node tools/content/check-migrations.mjs --dir crates/wyd-db/tests/contrato/fixtures/serie-schema`
   passa na fixture boa e **reprova** cada vício da fixture ruim com mensagem própria.
3. `cargo test -p wyd-db --lib --test contrato` verde (os dois testes de contrato leem a série viva).
4. `make migrations-apply` (up/down/up) verde com a série herdada **depois** das mudanças de `pg.mjs`
   — é o teste de que o reset multi-schema não quebrou o ciclo antigo.
5. `make docs-check` verde.

Só depois disso se escreve SQL. Enquanto 1–5 não fecham, qualquer migration nova é escrita contra um
leitor que a ignora.

**Estado (2026-11-21): em espera por decisão do dono.** O PR não foi executado; 1–5 continuam sendo
o aceite dele e **não** são pré-requisito de nenhum arquivo da série. Consequência aceita:
`make migrations-check` reprova na série nova por contagem (`{ migrations: 53, tables: 87 }` cravado
em `tools/content/check-migrations.mjs`) e `banco-parse` não enxerga `CREATE TABLE game.account (`
— nenhum dos dois vira gate da série nova enquanto isso, e o corte vertical de §3.2 é provado por
`psql` direto no PG17 efêmero.

**Enunciação (2026-11-18):** o **estado** do gate — que ele não existe hoje (`V`) — e o que fazer
enquanto isso (conferência manual dos oito itens) são lidos em
`docs/guia-desenvolvedor/como-adicionar-tabela.md` §6; o que a implantação assume do binário e da série
sem ele está em `docs/planos/plano-de-implantacao.md` §Pré-requisitos. Aqui ficam os **defeitos de cada
ferramenta** e o **critério de pronto** de §1.3, que é o aceite do PR quando ele for autorizado.

---

## 2. Formato e numeração

- O **formato mecânico** do arquivo — um `-- migrate:up` e um `-- migrate:down`, obrigatórios e não
  vazios, sem transação própria nem comando não transacional — é do runner: `src/migrate/spec.md` §2.
  Aqui ficam só as regras da **série**.
- `crates/wyd-db/migrations/NNNN_dominio.sql`, 4 dígitos, **contíguo**, sem lacunas; a numeração
  e a ordem são deste plano (§3). O diretório é o mesmo da série herdada; o runner o recebe por
  `WYD_MIGRATIONS_DIR` (`src/migrate/spec.md` §9) e não depende do nome da pasta.
- `-- migrate:up` e `-- migrate:down` **sozinhos na linha**; `CREATE TABLE schema.tabela (` na linha e
  `);` sozinho no fim — o parser do catálogo depende disso e quebra alto fora desse estilo.
- Sem `ALTER TABLE` no `up`; sem tabela partida entre arquivos; sem FK para arquivo posterior.
- Seed **não** entra na série: fica em `crates/wyd-db/seeds/`, sem marcador de migration. O `db-init`
  roda `conteudo.sql`, `dev.sql` e `staff.sql` só com `WYD_DB_SEED=1` (§4).
- A versão do schema é o total de arquivos aplicados no ledger: **37**. Não existe constante
  `SCHEMA_VERSION` no código (saiu na `B3`); quem conta é `contrato_migrations`. `down` derruba **no
  mesmo arquivo** o que o `up` criou.
- Arquivo aplicado é imutável: o runner compara arquivo e ledger e acusa drift (`src/migrate/spec.md`
  §4). Erro de desenho antes de aplicar = reescrever; depois = arquivo novo.

**Enunciação (2026-11-18):** o **procedimento** que aplica estas regras está em
`docs/guia-desenvolvedor/como-adicionar-migration.md` §Regra da série e §Passo a passo; o
**porquê** de cada uma, em `docs/arquitetura/migracoes.md` §2. Aqui ficam as regras como **contrato**
— inclusive o que o parser exige literalmente (marcadores sozinhos na linha) — e a numeração continua
sendo de §3, que nenhuma das duas enuncia. Regra nova entra aqui e aparece nas duas páginas na mesma
entrega.

---

## 3. A série (38 arquivos; 109 tabelas)
**Sem arquivo no repositório:** `db/roles.sql` — caminho gerado por `provision render`; nenhum outro
arquivo desta seção falta.

A contagem desta seção é **medida** (`M20`, fechada em 2026-11-18): dono único do número, nunca
estimativa, e é ela que `planos/metricas.md` cita.

Antes do arquivo 1 existe a **etapa 0**, que não é migration: `db/roles.sql`, os papéis do cluster —
artefato gerado por `wyd-db provision render`, especificado em `src/provision/spec.md`
(**planejamento**) e decidido em ADR-DB-0001. Ela não entra nesta tabela nem na contagem, porque papel
não é objeto do banco e não tem `up`/`down`.

O andamento de cada uma destas 37 páginas é controlado em `migrations-checklist.md`, na raiz desta
pasta de planejamento — e não em `migrations/`, que guarda só página de migration.

| # | Arquivo | Tabelas criadas |
|---|---|---:|
| 1 | `0001_bootstrap.sql` | 1 |
| 2 | `0002_ops_audit.sql` | 4 |
| 3 | `0003_portal_person.sql` | 3 |
| 4 | `0004_portal_access.sql` | 2 |
| 5 | `0005_game_account.sql` | 5 |
| 6 | `0006_game_character.sql` | 5 |
| 7 | `0007_game_session.sql` | 2 |
| 8 | `0008_game_skills.sql` | 5 |
| 9 | `0009_game_inventory.sql` | 3 |
| 10 | `0010_game_guild.sql` | 4 |
| 11 | `0011_game_economy.sql` | 10 |
| 12 | `0012_ops_delivery.sql` | 1 |
| 13 | `0013_content_taxonomy.sql` | 5 |
| 14 | `0014_content_item.sql` | 1 |
| 15 | `0015_content_skill.sql` | 1 |
| 16 | `0016_content_world.sql` | 13 |
| 17 | `0017_content_rules.sql` | 5 |
| 18 | `0018_content_overrides.sql` | 3 |
| 19 | `0019_content_maps.sql` | 2 |
| 20 | `0020_content_combat.sql` | 4 |
| 21 | `0021_content_quests_events.sql` | 6 |
| 22 | `0022_game_quests_events.sql` | 7 |
| 23 | `0023_views.sql` | 0 |
| 24 | `0024_portal_content.sql` | 4 |
| 25 | `0025_portal_mfa.sql` | 1 |
| 26 | `0026_admin_grants.sql` | 0 |
| 27 | `0027_ops_idempotency.sql` | 1 |
| 28 | `0028_portal_market.sql` | 11 |
| 29 | `0029_game_character_save.sql` | 0 |
| 30 | `0030_admin_conta.sql` | 0 |
| 31 | `0031_portal_read_views.sql` | 0 |
| 32 | `0032_portal_game_read_views.sql` | 0 |
| 33 | `0033_gateway_read_grants.sql` | 0 |
| 34 | `0034_custodia_listing_ref.sql` | 0 |
| 35 | `0035_sessao_portal.sql` | 0 |
| 36 | `0036_portal_gateway.sql` | 0 |
| 37 | `0037_portal_consent_rotacao.sql` | 0 |

Contagem por arquivo medida com `grep -c 'CREATE TABLE'`; soma **109 tabelas**.

**Total: 38 arquivos, 109 tabelas** e **7 seeds** em `crates/wyd-db/seeds/` (`admin`, `conteudo`,
`dev`, `mercado`, `personagens`, `portal` e `staff`).

O `0029_game_character_save.sql` é a **exceção registrada** à regra “sem `ALTER TABLE` no `up`”
(`docs/specs/fluxos/carregamento-e-save.md` §Decisão): o save precisa de CAS na mesma linha do
personagem, e editar `0006` depois de checksumado seria drift. Ele depende de `0006` e não muda a
contagem de tabelas.

O `0024_portal_content.sql` nasceu da decisão de 2026-11-20 no `wyd-portal` (`LAC-POR-02`/`LAC-POR-03`):
quatro tabelas em `portal` para notícia, banner, guia e versão de launcher. Ele vem **depois** de
`0023_views.sql` porque não tem FK de saída e nenhuma view o lê; renumerar as views não mudaria
dependência. O `0025_portal_mfa.sql` fecha a última peça que o portal pedia:
`portal.person_authenticator`, a credencial de segundo fator que `A20` reservou.

**DDL fechado:** **os 38 arquivos** fecham inteiros — nenhum nome fica sem coluna desenhada e nenhum
aguarda aprovação —, com o texto completo em `ddl-confirmado.md`. Nome de tabela nesta lista **não** é
DDL. Os seeds saíram da série para `crates/wyd-db/seeds/` (§4).

Os lotes de `0002` (`ops.config_revision`/`ops.config_change`), de `0006` (`game.character` e os
quatro satélites) e de `0008` (`character_skill` e os quatro satélites) foram aprovados em 2026-11-20
e contam na série, assim como o de `0009` (`character_item`, `vault_item` e `refine_pity`), aprovado em
2026-11-20 (§5.12), o de `0010` (`guild`, `guild_member`, `guild_relation` e `guild_tower`), aprovado
na mesma data (§5.13), e o de `0011` (economia, 10 tabelas), aprovado em §5.14.

O `0012` (`ops.delivery_queue`) fechou em 2026-11-20 (`ddl-confirmado.md` §5.16), junto com `M25`:
dreno com `SKIP LOCKED` e expurgo de 30 dias após `closed_at`. O `0013` (`content.taxonomy`: cinco
tabelas e `fn_fold`) fechou em 2026-11-20 (`ddl-confirmado.md` §5.17), com `slug` como PK e
`item_effect` como look-up. O `0014` (`content.item_catalog`) fechou na mesma data
(`ddl-confirmado.md` §5.18), e o `0015` (`content.skill_catalog`) também (§5.19). O `0016`
(`content.world`, 13 tabelas) fechou em 2026-11-20 (`ddl-confirmado.md` §5.21) e o `0017`
(`content.rules`, 5 tabelas) também (§5.22). O `0019` (`content.maps`, 2 tabelas) fechou em 2026-11-21
(§5.24) e, na mesma data, o dono aprovou os cinco lotes que faltavam: `0018` (`content.overrides`, 3
tabelas, §5.23), `0020` (combate, 4, §5.25), `0021` (quests, eventos e arena, 6, §5.26), `0022`
(estado de jogo, 7, §5.28) e `0023` (views, §5.29). Nenhum arquivo de DDL espera aprovação; os seeds
saíram da série (§4).

### 3.1 Por que esta ordem

1. **Identidade primeiro** (`0001`–`0007`): é a raiz do grafo e o que dá o corte vertical de §3.2.
   Nada de conteúdo é necessário para autenticar.
2. **`ops.audit_log` antes de tudo que audita** (`0002`), sem FK — auditoria nunca bloqueia escrita.
3. **`portal` antes de `game`**: `game.account.person_id → portal.person`. Jogo referencia a pessoa,
   nunca copia e-mail.
4. **Estado de jogador de leitura simples** (`0008`–`0011`) e **entrega** (`0012`, FK para
   `game.account`/`game.character` com `RESTRICT`).
5. **Conteúdo depois** (`0013`–`0021`): nenhuma tabela de conteúdo tem FK de saída para `portal`/`game`,
   então pode ser escrito em paralelo ao estado de jogo, sem risco de ordem.
6. **`0022`** é o único bloco de jogo com FK para `content` (`quest`, `arena`) — por isso fecha depois
   do conteúdo. **`0023`** (views) precisa de tudo.

### 3.2 Corte vertical (o que provar antes de continuar)

Com `0001`–`0007` aplicados em PG17 efêmero (7 arquivos, 22 tabelas):

- uma pessoa com e-mail e senha de portal autentica no BFF e recebe sessão viva — token opaco, só o `sha256` no banco (`A16`);
- cria a 1ª conta na vaga 1; a 6ª falha por `ux_account_slot`;
- o cliente 7662 faz login (login 16 B + senha 12 B + PIN 6 B), abre `game.session` e escolhe
  personagem; a segunda conexão da mesma conta é recusada por `ux_session_viva_por_conta`;
- 5 contas da mesma pessoa abertas ao mesmo tempo em canais diferentes **passam**;
- `portal` recebe `permission denied` ao escrever em `game`; `game` não lê `portal.person` cru.

As linhas de `game.server_channel` do teste vêm da **fixture** de `ddl-confirmado.md` §5.5, não de
seed: a série não semeia canal (grupo/`host`/`status_url` são dado de instalação).

Passar aqui autorizou o resto da série. Os sete arquivos estão em `crates/wyd-db/seeds/`; o `db-init`
aplica `conteudo.sql`, `dev.sql` e `staff.sql`, e os outros quatro são stubs vazios (§4).

---

## 4. Seeds: 26 arquivos herdados viraram 7

A série herdada tem **26 arquivos de seed**, dos quais **7 são patch** (`seed_campo_*`,
`seed_correcao_catalogo_game12_15`, `seed_sem_duplicatas`, `seed_campo_nomes`,
`seed_limpeza_fixtures_campo`). Patch de dado é dívida do dado de origem, não da série.

| Regra | Efeito |
|---|---|
| Correção de dado é feita no dado de origem, antes de o seed ser escrito, e não vira migration | a série nova não tem `seed_correcao_*` |
| Um arquivo por dataset gerado (taxonomia, item, skill, mundo, regras, quests/eventos) | 7 arquivos em vez de 26 |
| `content_version` incrementa uma vez por seed aplicado | continua sendo a versão do conteúdo |
| `content_source` (`path`, `sha256`, `size_bytes`, `row_count`) acompanha cada dataset | proveniência preservada |
| Idempotência por `ON CONFLICT DO NOTHING` só onde o dataset é reaplicável | seed roda uma vez; reaplicar não duplica |

Contagens a preservar (medidas em 2026-11-08/15): 3.220 itens, 55 efeitos, 154 skills (63 com
linhagem), 1.991 templates, 6.100 NPCs, 6.706 slots de loja, 161 `level_item`, 52 regiões, 49 itens
de chão, 14 passos de refino, 4 gemas, 4 cidades (no `0020`, `Q-M34-3`), 2 arenas e 3 eventos (no
`0027`), `content_version = 7`.

**Medição dos seeds legados (2026-11-27).** As contagens acima são as **declaradas** em 2026-11-08/15;
a medição abaixo é a que os arquivos de seed legados (`deprecated/crates/wyd-db/migrations/`) e o
dataset do 7662 (`deprecated/.agents/prompts/análises/wyd-db/database/plan/dados/`) sustentam hoje
(`V`, 2026-11-27). Onde as duas divergem, a diferença está nomeada; nenhuma contagem é ajustada por
média.

| Dataset | Declarada | Medida (`V`) | Divergência |
|---|---:|---:|---|
| taxonomia (`0016`) | 20+6+13+16 | 55 (20 sistemas, 6 classes, 13 linhagens, 16 categorias) | — |
| catálogo de item (`0017`) | 3.220 itens + 55 efeitos | 3.275 (3.220 + 55) | **3.216 de 3.220** com slot no `ItemList.bin`; 4 itens do catálogo não têm linha no cliente (`resumo.json`, `divergencias.present = 3216`) |
| catálogo de skill (`0018`) | 154 (151 + 3 Kersef), 63 com linhagem | 154 (151 + 3), 63 com linhagem | **124 de 151** registros não vazios no `SkillData.bin` (`skills.status = partial`); **63 × 69** com linhagem: o cabeçalho do `0021_seed_skill_lineage` conta 69, mas 6 repetiam o seed e o arquivo tem 63 `UPDATE` distintos |
| mundo (`0020`) | 1.991 + 6.100 + 6.706 + 161 + 52 + 49 | 15.142 + 12 de `content_source` | **+83** fora da conta declarada: `guard_spawn` 5, `guard_spawn_reward` 27, `mob_merc` 1, `game_setting` 25, `game_matrix` 20, `guild_zone` 5 |
| regras (`0023`) | 14 passos + 4 gemas (SANC, combine e acessório sem número) | 158 (15 + 4 + 36 + 36 + 67) | **15 × 14 passos**: o passo 11 (+10→+11, Poeira de Lac) ficou fora da conta declarada; gemas **4 = 4**, sem divergência; 36 SANC, 36 combine e 67 acessório medidos |
| quests e eventos (`0027`) | "cadeia" (sem número) + 3 eventos + 2 arenas | 16 (1 quest + 4 passos + 3 recompensas + 3 eventos + 3 agendas + 2 arenas) | a cadeia medida é **1 quest**; as **4 cidades** não entram neste seed (destino em `proposta-decisoes-seeds.md` `Q-M34-3`) |

**Total medido: 18.800 linhas** (55 + 3.275 + 154 + 15.142 + 158 + 16), das quais **18.417** nos dois
seeds de volume (`0017` e `0020`) e **383** nos quatro curados.

**Decisão de 2026-11-27 (dono) — `M34`.** Exceção pontual ao "sem gerador" para `0017` e `0020`
(A em `Q-M34-1`), com script **descartável** (A em `Q-M34-2`): o script roda fora do repositório e o
que fica versionado é o TSV, o seed e a linha de `content_source`. Valem as condições de
`proposta-decisoes-seeds.md` §5 — só os dois arquivos; só linha medida; ausência em `ausentes.tsv`;
diff contra o seed legado; nada de valor por default, média ou "parecido"; revisão do dono; a exceção
expira quando os dois arquivos existirem. A regra continua valendo para `0016`, `0018`, `0023` e
`0027`. As **4 cidades** entram em `game.city` pelo `0020` (A em `Q-M34-3`), com `map_id` nulo e sem
`region_id`; o `0027` não as carrega.

**O que falta em cada seed (2026-11-21)** — dado de origem, nunca ferramenta: `0016` reconferir as
contagens de taxonomia; `0017` recontar itens e efeitos do catálogo; `0018` curadoria de classe e
linhagem das skills; `0020` recontar templates, NPCs, lojas, níveis, regiões e itens de chão; `0023`
conferir valores de refino, gemas, SANC e composição; `0027` fechar a cadeia de quests do 7662 e o
calendário de eventos. Enquanto o dado não estiver conferido, o arquivo não é escrito.

**Como os 7 seeds nasceram (2026-12-03):** à mão, arquivo por arquivo, a partir do DDL fechado e do
dado conferido na fonte. Cada linha foi escrita e revisada como qualquer outra da série — não há
gerador, saída de script ou dependência de ferramenta. O bloqueio de dado foi fechado: os cabeçalhos
registram hash, comando e contagem, a cadeia limpa aplica os sete e `content_version` fecha em 7. O que
resta em `migrations-checklist.md` §2 é a página/aceite, não a migration.

**Decisão de 2026-11-23 (dono), executada em 2026-12-03:** a fonte dos sete seeds é o **cliente 7662
medido**, e cada dataset foi recontado/curado antes de a linha ser escrita; nenhum valor de
2026-11-08/15 virou verdade sem reconferência. Os sete estão em `crates/wyd-db/seeds/`: `conteudo.sql`,
`dev.sql` e `staff.sql` têm dado e rodam no `db-init`; `admin.sql`, `mercado.sql`, `personagens.sql` e
`portal.sql` são stubs vazios, sem `INSERT`. A página/aceite de cada um é o que resta. Isso não foi gerador nem licença para inventar linha; foi prioridade e fonte.

---

## 5. O que sai e o que entra

**Não volta:** `character_session` (vira `game.session` com `account_id`), `pin_reset_token` (vira
`game.pin_reset`), `account_play_code` e `donate_topup_order` (Cold Path comercial, fora do schema),
`accounts` (vira `game.account` + `portal.person`), os 7 seeds de patch, os 4 arquivos absorvidos
(`0030`, `0031`, `0034`, `0053` da série antiga).

**Entra:** `ops.login_attempt` (trilha de falha de autenticação — hoje só existe contador),
`portal.person_profile` e `portal.person_consent` (PII e base legal isoladas),
`portal.person_token` (recuperação de senha, verificação de e-mail e troca de endereço da pessoa, com `purpose` explícito — `M5`, 2026-11-17),
`game.session.channel` com FK composta para `game.server_channel` (topologia com um dono),
`content.arena` separado de `game.arena_*` (definição × partida), `ops.config_revision`/`config_change`
(overlay com revisão e autoria, em vez de sobrescrever a taxa base).

**Decisões que mexeram nesta lista e já fecharam** (corte vertical não travado por nenhuma): `A17`
— conta não é transferível nem vendável, então `0005` não tem objeto de titularidade; `A19` — loja e
cash existem, com 6 tabelas em `portal` e 4 em `game`, e `0011` mantém as 10; e `A18` — a conta nasce
só no portal e `game.account.person_id NOT NULL` é a fronteira. As três fecharam em 2026-11-19
(`lacunas.md` §2.2).

---

## 6. Troca da série: concluída

A troca foi feita na `B3` (2026-12-12): a série herdada de 53 arquivos saiu, os 33 restantes foram
renumerados para `0001`–`0033` e o dado saiu da série para `crates/wyd-db/seeds/`. A cauda `0034`–`0037`
entrou depois (`0034_custodia_listing_ref`, `0035_sessao_portal`, `0036_portal_gateway` e
`0037_portal_consent_rotacao`). Hoje a série viva tem **38 arquivos** e o rollback é `git revert` do
commit da troca ou a tag `pre-serie-0.1.0`.

O que a troca deixou fora da série: os 7 seeds (`admin`, `conteudo`, `dev`, `mercado`, `personagens`,
`portal`, `staff`). O `db-init` aplica `conteudo.sql`, `dev.sql` e `staff.sql` só com `WYD_DB_SEED=1`
(o `docker-compose.override.yml` liga essa variável); `admin`, `mercado`, `personagens` e `portal` são
stubs vazios. Nenhum deles tem marcador de migration nem linha no ledger.

## 7. Gates de aceite da série

| Gate | Critério |
|---|---|
| estrutura | 38 arquivos contíguos; 0 tabela ao fim do `down` (somando os 4 schemas) |
| catálogo | 109 tabelas + 2 views no documento gerado, todas com schema, nota e fonte |
| tipos | nenhum `serial`, `timestamp`, `money`, `varchar`, `enum` na série |
| constraints | 100% nomeadas; toda constraint tem teste que a viola e recebe o erro esperado |
| fronteira | `permission denied` para portal escrevendo em `game`; jogo lendo `portal.person` |
| conteúdo | contagens de §4 idênticas às medidas, `content_version = 7` |
| vertical | o corte de §3.2 passa com o cliente 7662 (login + PIN + seleção + 5 contas) |
| ambiente | o contrato de ambiente vale em todo binário: DSN ausente falha **nomeando-a** e nenhum lê `DATABASE_URL` (`src/provision/spec.md` §3) |

---

## 8. Riscos

| Risco | Efeito | Mitigação |
|---|---|---|
| Ferramentas não atualizadas antes do SQL | tabela "desaparece" do catálogo sem erro; `down` verde falso | adiado por decisão do dono (2026-11-17); mitigação enquanto isso = conferência manual de §7 e contagem por `psql` no PG17 efêmero; o PR (§1.3) volta quando autorizado |
| `search_path` ausente na conexão do servidor | query de `game.account` cai na tabela homônima de outro schema (ou falha) | schema explícito em toda query ou role com `search_path` fixo; teste de fronteira |
| Big bang sem build verde até `0007` | semanas sem `cargo test` útil | corte vertical de §3.2 como primeiro gate |
| Conteúdo escrito antes do corte vertical | retrabalho se o modelo de conta mudar | conteúdo é independente: só começa depois de `0001`–`0007` verdes |
| Seed escrito divergir do medido | perda silenciosa de itens/NPCs | conferir contagem e `sha256` por dataset em `content_source` antes de escrever o arquivo |
| Renomear 87 tabelas antigas | links e docs quebrados | catálogo gerado + `check-docs-consistency` + `modelo-banco.md` na mesma entrega |
| Série antiga apagada cedo demais | perde referência de comparação | não é apagada (§6): fica congelada em `migrations/` como referência e rollback |
| Duas séries divergirem em silêncio | ferramenta valida uma e a outra apodrece | todo alvo de verificação aceita `SERIE` e o PR de ferramentas roda nas duas (§1.3) |

---

## 9. Etapas de código (a execução da série)
**Sem arquivo no repositório:** `db/roles.sql` — caminho planejado (ou nome do legado citado como referência); nenhum desses arquivos está versionado hoje.

1. **[adiado em 2026-11-17]** PR de ferramentas (`banco-parse`, `check-migrations`, `pg`, `catalogo.rs`,
   `src/migrate/`)
   + fixture, com o critério de pronto de §1.3 nas **duas** séries. Sem autorização, este passo não
   existe: o próximo é o 2.
2. `provision render` (gera `db/roles.sql`) + `provision apply` no banco (papéis e o estado de
   `public`, fora da série; `src/provision/spec.md` §4) + compose com uma conexão por role.
3. `0001`–`0007` em `migrations/`, com **corte vertical** provado no 7662 (PG17 efêmero).
4. `0008`–`0012` (estado de jogo restante + entrega) e `0013`–`0021` (conteúdo).
5. `0022`–`0023` (estado dependente de conteúdo + views).
6. Catálogo, `banco-verify` e docs.
7. **Troca da série** (§6): os 53 herdados saíram, a série viva é `0001`–`0037`.

Os adendos e a cauda (`0024`–`0037`) entraram depois do `0023`, na ordem dos arquivos: grants, mercado,
save, conteúdo do portal, MFA, views de leitura e rotação de sessão/consentimento. Nenhum deles tem FK
de saída para `content`.

Os passos 3–7 estão fechados. A série não muda mais sem arquivo novo.

**Enunciação (2026-11-18):** a **ordem de implantação** (provisionar papéis, aplicar a série,
semear, subir serviços, verificar) está em `docs/planos/plano-de-implantacao.md` §Ordem, com o
"como falha" de cada etapa. Esta seção é a ordem de **construção** da série — ferramentas, corte
vertical, troca — e não serve de playbook: quem instala segue a página. Passo novo de construção
entra aqui; de implantação, lá.

---

## 10. O que este plano não decide

Regra de produto (§5), retenção final por tabela (`M22`), se a loja/cash existe (`A19`), e o formato
de `audit_log.actor` (`M18`). **`M18` está decidido (2026-11-17):** a proposta `M18-A` foi aprovada —
`actor_kind` + `actor_id` + `actor_ref`, 3 CHECKs de coerência, índice `ix_audit_actor` e **sem FK por
desenho**, detalhada em `lacunas.md` §2.3. `0002_ops_audit.sql` nasce assim; não é mais pergunta
aberta. As três de produto travam `game.account`/`portal`, não o corte vertical.
