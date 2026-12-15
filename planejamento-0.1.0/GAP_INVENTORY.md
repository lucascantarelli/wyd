# Gap Inventory — wyd-db, wyd-admin, wyd-portal

Data: 2026-12-14. Base: os cinco planos referenciados e o estado real do repositório.

## Varredura de documentação (2026-12-14)

Números medidos nesta campanha, com o comando que prova cada um. Onde um número antigo aparece no
resto deste arquivo, ele é **registro datado** da verificação daquele dia, não pendência.

| Fato | Medido | Como foi conferido |
|---|---|---|
| Série de migrations | **38** `.sql`, `0001`–`0038` | `ls crates/wyd-db/migrations/*.sql \| wc -l` = 38 |
| Páginas em `migrations/` | **40** `.md` = 38 páginas de migration + `index.md` + `serie-e-regras.md` | `ls planejamento-0.1.0/wyd-db/migrations/*.md \| wc -l` = 40 |
| Seeds | **7** em `crates/wyd-db/seeds/`, **0** na série | `ls crates/wyd-db/seeds/`; os seis `00NN-seed-*` saíram em `B3` (2026-12-12) |
| ADRs | **51** em disco (`find wyd-docs/docs -name 'adr-*.md' \| wc -l`, remedido em 2026-12-15), **13** índices, **0** fora do índice, **0** link de índice sem arquivo | script que casa cada `adr-*.md` com o `adr/index.md` do sistema |
| Verificador de links | **764** páginas, **1** link quebrado — o exemplo proposital de `estilo-e-linguagem.md:79` | `links-check.mjs` nas duas árvores |
| Páginas órfãs | **0** (eram 2 em `wyd-client/docs/referencia/`) | script de menções; as duas foram ligadas em `programa-de-captura.md` §7 |
| Gate da documentação | **removido** em 2026-12-14: 6.483 linhas e 14 domínios saíram, junto com 185 testes; `make doc-build` passou a validar o site | `ADR-OPS-0023`; `LIMPEZA-2026-12-14.md` §8.10 |

## Gaps medidos em 2026-12-15 (revisão do planejamento)

Ver `revisao-do-planejamento-2026-12-15.md`. Fatos novos que afetam o estado:

- **`wyd-client/` ausente:** `ls wyd-client` falha e `git ls-files wyd-client | wc -l` = 0. A CLI
  `wyd-captura` e o adaptador `serverlist-7662` descritos em `programa-de-captura.md` e
  `roteiro-manual-de-captura-a1.md` não estão na árvore; a captura A1 precisa da CLI restaurada antes
  de operar (`LCLI-03`/`LPRT-03`/`LPRT-06` seguem bloqueadas por prova, não por decisão).
- **`wyd-ops/src/` ausente:** o CLI Python `wyd-ops` (gate e build do site) não existe na árvore;
  `make doc-build` chama `uv run zensical` direto em `wyd-docs/`. Documentos que citam
  `wyd-ops/src/wyd_ops/...` descrevem estado anterior à limpeza de 2026-12-14.
- **`.freebuff/hooks/` ausente:** só existem `.freebuff/.gitignore` e `.freebuff/project-id`; hook de
  sessão, se usado, fica em Settings → Hooks do cliente.
- **MCP `freebuff-memory` vazio:** `read_graph` devolveu `{"entities": [], "relations": []}` em
  2026-12-15; `ia-e-skills.md` ainda descreve `server-memory` com grafo em `C:\Users\Canta\wyd-memory.jsonl`.

## wyd-db

### Executado (V)
- Reorganização W2 (renomeação migracao/provisionamento) concluída.
- W3 (domínio, porta, adaptador, aplicação) concluída: árvore-alvo presente em `crates/wyd-db/src/`;
  o SQL dos agregados foi movido para `adaptador/postgres/gateway/` e `sqlx` não aparece em
  `dominio/`, `porta/` nem `aplicacao/`.
- W4 (absorção) concluída: agregados absorvidos; `sqlx` do `wyd-admin/src` = 0.
- W1 (divisão do SQL) concluída (2026-12-12): `adaptador/postgres/pg.rs` (628 linhas) dividido em `personagem.rs`, `sessao.rs`, `entrega.rs`, `economia.rs`. `mod.rs` atualizado, todas as referências `pg::` substituídas. Build verde.
- Planos marcados como aceito em 2026-12-12.

- W0 (páginas) concluída (2026-12-12): diretórios e páginas por agregado criadas (12 agregados), erro.md, modelo.md, pool.md. 36 páginas antigas marcadas substituído.
- B2 (modelagem) concluída (2026-12-12): revisão por agregado, 109 tabelas, 100 FKs, 433 CHECKs, 46 triggers.
- B3 (série nova) concluída (2026-12-12): 6 seed files removidos, 33 arquivos renumerados (0001-0033), dados movidos para seeds/conteudo.sql. A série tem hoje **38** arquivos (`V`, 2026-12-14).
- B4 (seeds) concluída (2026-12-12): 7 seed files criados (dev, staff, personagens, conteudo, mercado, portal, admin).
- B5 (segurança) concluída (2026-12-12): 6 papéis, GRANT por schema, retenção documentada.
- W5 (limpeza) concluída (2026-12-12): dead code removido, pg.rs dividido, grants::aplicar implementado.
- grants::aplicar implementado em adaptador/postgres/concessao.rs (2026-12-12).
### Gaps / pendências
1. **W0 (páginas) — CONCLUÍDO (2026-12-12).** Estrutura de diretórios e páginas por agregado criadas (personagem, sessao, entrega, economia, concessao, conta, idempotencia, mercado, conteudo, controle, moderacao, canal) em src/dominio/, src/porta/, src/adaptador/postgres/. Páginas erro.md, modelo.md, pool.md criadas. 36 páginas antigas de src/migrate/ e src/provision/ marcadas como substituído. Renomeação de migracao/provisionamento aplicada.
2. **W5 (limpeza) — CONCLUÍDO (2026-12-12).** `repo/` removido (virou porta/ + adaptador/). pg.rs removido (dividido em personagem/sessao/entrega/economia). Import não usado removido de sessao.rs. Páginas antigas marcadas como substituído. Grants::aplicar implementado. Dead code removido.
3. **B2 (modelagem e integridade) — CONCLUÍDO (2026-12-12).** Revisão por agregado documentada. 109 tabelas, 100 FKs, 433 CHECKs, 46 triggers mantidos. Índice ix_market_escrow_listing_retido documentado. Consultas medidas (6 de 87 do admin). ddl-confirmado.md atualizado com nova série.
4. **B3 (série nova) — CONCLUÍDO (2026-12-12).** 6 arquivos de seed removidos da série (0016, 0017, 0018, 0020, 0023, 0027). 33 arquivos (hoje **38**, medido em `crates/wyd-db/migrations/`) restantes renumerados (0001–0033). Dados movidos para seeds/conteudo.sql. contrato_migrations atualizado (0033). banco-catalogo.md atualizado com novos nomes de arquivo.
5. **B4 (seeds) — CONCLUÍDO (2026-12-12).** Arquivos seeds/{dev,staff,personagens,conteudo,mercado,portal,admin}.sql criados. conteudo.sql com dados da série antiga (19.119 linhas). staff.sql com conteúdo inicial. dev.sql mantido.
6. **B5 (segurança e docs) — CONCLUÍDO (2026-12-12).** 6 papéis documentados. GRANT por schema documentado. Retenção: 90 dias entrega, 180 dias auditoria. ADRs referenciados. Segredo nunca em seed (hash argon2id).
7. **Índice de custódia — CONCLUÍDO (2026-12-13).** `0034_custodia_listing_ref.sql` cria
   `ix_market_escrow_listing_retido`; DDL em `ddl-confirmado.md` e página própria.
8. **Consultas restantes — CONCLUÍDO (2026-12-13).** `crates/wyd-db/scripts/explain_cobertura.py`
   extrai as leituras literais e os `concat!` do crate e mede cada uma com
   `EXPLAIN (ANALYZE, BUFFERS, COSTS OFF)` no banco recriado: **67 leituras distintas, 0 falhas de
   `PREPARE`/`EXPLAIN`**, todas abaixo de 2 ms. Os únicos `Seq Scan` são `pg_namespace` (catálogo) e
   `schema_migrations` (38 linhas); nenhum índice novo se justificou. A consulta `meus` continua
   coberta por `ix_market_listing_vendedor_criado` (`0038`); a série tem 38 arquivos.
9. **0039 renumerada para 0033 — CONCLUÍDO.** `migrations-checklist.md` linha 33 registra
   `0033_gateway_read_grants.md` como `concluída`, com página em `migrations/0033_gateway_read_grants.md`.
10. **Teto de 300 linhas — CONCLUÍDO (2026-12-13).** A guarda de `wyd-db` está verde; o maior módulo
    de `src/` tem **300 linhas** (`porta/controle/mod.rs`). A lista antiga desta linha (executor.rs 878,
    porta/mercado.rs 835 etc.) descrevia a árvore antes de W1–W5 e não vale mais.
11. **Testes de sistema — RESOLVIDO (2026-12-12).** 60/60 passam via docker compose (db + db-init). Env vars: WYD_DB_TEST_CONTAINER + WYD_DB_TEST_DSN.

### Dead code / obsoleto
- Páginas antigas `src/migrate/*` e `src/provision/*` (36 páginas) deveriam estar `substituído`.
- `adaptador/postgres/pg.rs` removido (dividido em W1).

### Fechamento da API e da auditoria (2026-12-13)
- **W2 concluído de fato.** A tabela §4.2 foi aplicada no crate: `ErroMigracao`, `ConfiguracaoMigracao`,
  `Comando`, `Alvo`, `Relatorio`, `Versao`, `SomaVerificacao`, `MigracaoArquivo`, `MigracaoAplicada`,
  `Plano`, `ConjuntoMigracoes`, `Fonte`/`ErroFonte`, `Historico`/`ErroHistorico`, `Trava`, `Eventos`,
  `ErroProvisionamento`, `ErroConfiguracaoProvisionamento`, `EspecificacaoPapel`, `PAPEIS`,
  `PAPEL_DONO`, `PAPEL_MIGRADOR`, `vinculos`, `gerar`, `PapelObservado`, `Plano`/`Etapa`,
  `Catalogo`/`ErroCatalogo`, `Aplicador`/`ErroAplicador` e `AdaptadorProvisionamento`. Os módulos
  `erro/mod.rs` e `error.rs` viraram `erro.rs`; os testes e binários acompanham.
- **`SCHEMA_VERSION`.** `crates/wyd-db/src/lib.rs` declara `SCHEMA_VERSION = 38`; o contrato compara o
  valor com o topo da série, para uma migration nova não passar sem atualizar a versão.
- **W3 fechado no código.** O SQL dos agregados saiu de `porta/`: os 25 módulos operacionais foram
  para `crates/wyd-db/src/adaptador/postgres/gateway/` e `porta/` ficou com fachadas que preservam os
  caminhos do `wyd-admin`. O lote de save também foi para
  `adaptador/postgres/gateway/salvar_personagem/`: a transação, o CAS e as quatro linhas 1:1 vivem no
  adaptador. `aplicacao/salvar_personagem` mantém o caminho público e só guarda tipos, fila e a
  chamada à porta. `grep` de `sqlx`, `PgPool`, `PgConnection`, `.begin(` e `.commit(` em `dominio`,
  `porta` e `aplicacao` = **0**. A guarda `dominio_porta_aplicacao_sem_sqlx` prova a regra. A
  exigência vem de `proposta-reorganizacao-em-camadas.md` §5 — “`aplicacao` sem `adaptador`” — e da
  decisão `D7` (“`admin`... no `Transaction`”); não há cláusula que autorize transação crua na
  aplicação.
- **Lista item-a-item.** W2 nomes §4.2: **implementado** (`src/migracao`, `src/provisionamento`; 0
  nomes antigos). W3 SQL/driver fora de domínio, porta e aplicação: **implementado** (`gateway/` +
  guarda). W4 `sqlx`
  do admin: **0** em `crates/wyd-admin/src`. W5 `repo/` e teto: **implementado** (diretório ausente;
  maior módulo 300). B1 consultas: **implementado** (67 medidas, 0 falhas). B2 catálogo: **109
  tabelas, 0 FKs não validadas**. B3 série: **38 migrations contíguas**. B4 seeds: **7 arquivos** e
  contagens de deploy. B5 papéis/grants: **auditoria append-only e `PUBLIC` fechados**. Revisão de
  migrations: **`--test contrato` 17/17**. `SCHEMA_VERSION`: **38**. Scripts de verificação:
  **`scripts/auditoria.sql` e `scripts/explain_cobertura.py`**. TODO/stub/alias legado: **0** em
  `src/`.
- **Auditoria executável.** `crates/wyd-db/scripts/auditoria.sql` valida ledger, catálogo de 109
  tabelas, FKs validadas, índices válidos, PK em toda tabela, `GRANT` de auditoria append-only,
  `PUBLIC` sem `CREATE` em `public`, contagens dos seeds e coerência de personagem, item, anúncio,
  custódia e carteira. Resultado no banco recriado: todas as consultas em `0` ou no valor esperado.
- **Fechamento da transação (2026-12-14).** O lote de save saiu de `aplicacao/salvar_personagem`:
  `adaptador/postgres/gateway/salvar_personagem/` contém a transação, o CAS e as quatro linhas 1:1.
  O caminho público continua em `aplicacao::salvar_personagem`, que só guarda tipos, fila e a chamada
  à porta. `grep` de `sqlx`, `PgPool`, `PgConnection`, `.begin(` e `.commit(` em `dominio`, `porta`
  e `aplicacao` = **0**; a guarda `dominio_porta_aplicacao_sem_sqlx` passa **2/2**. A cláusula que
  obriga isso é §5 de `proposta-reorganizacao-em-camadas.md` (“`aplicacao` sem `adaptador`”); não há
  exceção no plano. O teste `provision_pg` limpava com `DROP OWNED` sem `CASCADE`, o que falhava no
  Compose porque os schemas pertencem a `wyd_owner`; a limpeza agora usa `CASCADE` e o teste prova
  **2/2** no banco real.
- **Deploy final.** `make db-deploy-check` recriou o volume, aplicou 38 migrations e os sete seeds,
  subiu admin e portal e autenticou `admin@wyd.local`. Depois do deploy: auditoria **38/38** no
  ledger, **109 tabelas**, **0** FKs não validadas, **0** índices inválidos, **0** tabelas sem PK,
  **0** órfãos e **0** divergências de carteira; `explain_cobertura.py` mediu **67 leituras, 0 falhas**.
  Suítes PostgreSQL: `sistema` **60/60**, `runner` **8/8**, `provision` **2/2** e `reversibilidade`
  **3/3**.
- **Suítes medidas.** `--lib` 107/107, `--test contrato` 17/17, `--test guarda` 2/2,
  `--test unidade` 34/34, `--test sistema` 60/60, `--test runner` 8/8, `--test provision` 2/2 e
  `--test reversibilidade` 3/3 (ciclo em banco separado).

### Ordem de execução wyd-db
B0 (aceito ✓) → W0 (páginas) → W1 (feito ✓) → W2 (feito) → W3 (feito) → B1 (feito) → B2 (modelagem) → B3 (série nova) → B4 (seeds) → B5 (segurança/docs) → W5.

## wyd-admin

### Executado (V)
- Estrutura em camadas presente.
- sqlx movido para dev-dependencies.
- ADR-ADM-0003 aceito.
- tests/guarda.rs com 3 testes.
- Portal path corrigido.
- Planos marcados como aceito.
- P4 (fronteira wyd-db) concluído (2026-12-12): src/banco/ removido, movido para bootstrap/banco/. SQL já no wyd-db. Referências atualizadas.
- P5 (limpeza e documentos) concluído (2026-12-12): src/parametros.rs removido. Lógica migrada para adaptadores/entrada/http/requisicao.rs. Referências atualizadas.
- P6 (guarda) concluído (2026-12-12): tests/guarda.rs com 3 testes. Todos passam.
- Alvo `papel` concluído (2026-12-13): `tests/sistema/papel.rs` deixou de ser esqueleto e prova
  `401`, `403` e o `GRANT` real do `wyd_admin`.
- Contas fixas e fallback de autenticação removidos (2026-12-13): não há `admin1`..`admin5` em
  `crates/`, `wyd-portal/` nem `wyd-ops/`; os seeds leem `WYD_ADMIN_ACCOUNTS`, e o gateway exige
  `WYD_ADMIN_SERVICE_TOKEN` (admin) e `WYD_ADMIN_TOKEN` (portal).
- Compose com `admin` e `portal` (2026-12-13): o `docker-compose.yml` ganhou os serviços `admin` e
  `portal`; o override de dev ganhou `build:` e portas de loopback. O `admin` depende do `db-init`
  concluído e o `portal` depende do `admin` saudável. `docker compose up -d --wait db db-init admin
  portal` subiu os três containers saudáveis; `/health` do admin respondeu `{"status":"ok"}` e
  `/api/health` do portal respondeu `{"ok":true,"service":"wyd-portal"}`.

### Gaps / pendências
1. **P4 (fronteira wyd-db) — CONCLUÍDO (2026-12-12).** src/banco/ removido (movido para bootstrap/banco/). SQL já estava no wyd-db (porta/ + adaptador/postgres/). sqlx ausente de produção. Todas as referências atualizadas (src/ e tests/).
2. **P5 (limpeza e documentos) — CONCLUÍDO (2026-12-12).** src/parametros.rs removido. Lógica migrada para adaptadores/entrada/http/requisicao.rs (dividir, Parametros, decodificar + 4 testes). Referências atualizadas em conteudo/mod.rs, rotas/mod.rs, busca.rs, consulta.rs. docs podem precisar de revisão.
3. **P6 (guarda) — CONCLUÍDO (2026-12-12).** tests/guarda.rs com 3 testes (sqlx, 300 linhas, dominio IO). Todos passam. Guarda reprova violação por nome de módulo.
4. **Alvo `papel` — CONCLUÍDO (2026-12-13).** `tests/sistema/papel.rs` tem três cenários: o
   processo real devolve `401` sem token e `403` para `member`, e `wyd_admin` recebe `42501` ao tentar
   `DELETE` em `game.account_moderation`. Rodada filtrada: 3/3; alvo `sistema` completo: 97/97.
5. **Teto de 300 linhas — CONCLUÍDO.** O maior módulo de `src/` tem **290 linhas**
   (`adaptadores/entrada/http/despacho.rs`); a lista antiga (`dto.rs` 395, `configuracao.rs` 332) já
   não vale.
6. **G1 prova de ponta a ponta — CONCLUÍDO (2026-12-13).** O E2E do portal sobe o `wyd-admin` real
   com gravador de chamadas; ver a seção P4 do portal.
7. **Aliases em inglês — CONCLUÍDO (2026-12-13).** `AuthError`, `AuthConfig`, `with_token`, `verify`,
   `verificar_token` e `trace_id` foram removidos de `autenticacao.rs`. Na revisão deste fechamento
   também saíram os aliases mortos `Role`, `IdempotencyError`, `ModerationError`, `ModerationStore` e
   `IdempotencyStore`; `grep` por esses cinco nomes em `crates/wyd-admin/src` = 0. `config_padrao`,
   `extrair_trace_id` e o servidor em memória `servir`/`atender` também saíram. O adaptador de
   autenticação não lê mais ambiente: `bootstrap/configuracao.rs` lê os quatro tokens e
   `bootstrap/composicao.rs` monta o `ConfigAuth`.
8. **Contas fixas e credenciais padrão — CONCLUÍDO (2026-12-13).** `staff.sql` já lia
   `WYD_ADMIN_ACCOUNTS`; `portal.sql`, `personagens.sql`, `mercado.sql` e `admin.sql` leem a mesma
   lista por ordem, sem login fixo. Não existe mais `config_padrao()` nem token padrão: sem
   `WYD_ADMIN_SERVICE_TOKEN`, `montar()` recusa subir com `AuthAusente`. O portal não tem mais
   `WYD_ADMIN_TOKEN ?? "admin-token"` em nenhum adaptador. Os testes de processo recebem tokens de
   fixture por ambiente. `seeds-aceite.sh` prova a lista de uma conta; `db-deploy-check` prova a lista
   de cinco do `.env`.
9. **Evidência da remoção — CONCLUÍDO (2026-12-13).** `grep -R "admin[1-5]" crates/ wyd-portal/
   wyd-ops/` = 0; `grep` pelos cinco aliases mortos em `crates/wyd-admin/src` = 0. Suítes medidas:
   `cargo test -p wyd-admin --lib` **134/134** (caiu de 135 porque o teste unitário do
   `extrair_trace_id` removido saiu), `--test contrato` **23/23**, `--test guarda` **3/3**
   e `--features pg --test sistema` **97/97**. `make db-deploy-check` recriou o volume, aplicou **38
   migrations** e os **sete seeds**, confirmou as contagens e autenticou a conta do `.env` (login
   `admin1@wyd.local`); `seeds-aceite.sh` passou com `WYD_ADMIN_ACCOUNTS=["staff"]` e **7 consultas
   em 0**. Duas execuções extras do `db-init` deram **0 migrations aplicadas, 38 puladas**, com as
   contagens estáveis: pessoas 2, contas 6, personagens 10, anúncios 10, custódias 10, carteiras de
   mercado 6, carteiras de jogo 5, extrato 13, lances 8, transações 3, notificações 6, reputação 6,
   auditoria 33, perfis 2 e consentimentos 4.

### Dead code / obsoleto
- (nenhum — `src/banco/`, `src/parametros.rs`, os cinco aliases ingleses, `config_padrao`,
  `extrair_trace_id` e o servidor em memória `servir`/`atender` foram removidos)

### Ordem de execução wyd-admin
P0 (feito ✓) → P1 → P2 → P3 → P4 (feito ✓) → P5 (feito ✓) → P6 (feito ✓).

## wyd-portal

### Plano consolidado do portal (2026-12-14)
- **Documento único, aceito.** `planejamento-0.1.0/wyd-portal/docs/planos/reorganizacao-em-camadas.md`
  cobre a reorganização em camadas e a entrega de acesso pelo Compose/browser. O dono aceitou em
  2026-12-14 e a `P7` foi executada no mesmo dia.
- **Escopo entregue.** O Compose declara `admin` e `portal`; os Dockerfiles existem em
  `wyd-ops/wyd-admin.Dockerfile` e `wyd-ops/wyd-portal.Dockerfile`; o portal não recebe
  `DATABASE_URL` e chama `WYD_ADMIN_URL`. O alvo usa `http://127.0.0.1:${WYD_PORTAL_PORT:-3000}`,
  a ordem `db → db-init → admin → portal`, `docker compose down -v` + `up -d --build`, `curl` em
  `/`, `/login` e `/api/health`, e abertura no navegador.
- **P7 executada (2026-12-14, `V`).** Duas subidas a partir de volume vazio: `db`, `admin` e
  `portal` `healthy`, `db-init` exit 0; `/` e `/login` 200; `/api/health` 200 com
  `{"ok":true,"service":"wyd-portal"}`; 0 segredos no HTML; login de staff abriu `/admin`; o
  smoke Playwright contra o Compose passou **1/1** nas duas execuções. O Compose, os Dockerfiles e a
  aplicação não precisaram de alteração; o smoke só perdeu a dependência do e-mail no título.

### Executado (V)
- Estrutura em camadas presente.
- Módulos mortos removidos.
- Caminho plano aplicado.
- src/banco/, src/admin/ e src/cache/ removidos (movidos para adaptadores/saida/). typecheck verde.
- E2E portado para 9 arquivos por assunto, todos < 300 linhas.
- E2E admin, mercado, personagem passando após correções.
- Planos anteriores aceitos; a revisão consolidada de 2026-12-14 foi aceita e a `P7` executada.
- Mock admin armory agora resolve item_catalog e skill_catalog/skill_lineage.
- next.config ganhou headers X-Robots-Tag para /personagem/*.

### Gaps / pendências
1. **P4 (fronteira gateway, G1–G5) — CONCLUÍDO (2026-12-13).** G1 (leitura pública), G3 (sessão, `0035`), G2 (conta, CMS, painel, `0036`) e G4 (mercado, `0036`/`0037`) estão no `wyd-admin`: catálogo `Rota::Portal`, regra em `dominio/portal/`, SQL em `crates/wyd-db/src/adaptador/postgres/portal/` e `GRANT` em `0036_portal_gateway.sql` + `0037_portal_consent_rotacao.sql`. O portal não tem mais `pg` nem `.query(` em `src/`; o cliente único é `src/adaptadores/saida/gateway/portal.ts`. Testes: `wyd-admin --features pg --test sistema` 94/94, `portal_pg` 7/7, portal `typecheck`/`test:unit`/`build` verdes. O `wyd-portal/tests/comum/setup.mjs` não copia mais o SQL do `wyd-db`: sobe o `wyd-admin` real (`target/debug/wyd-admin`) e põe um gravador na frente dele, que anota `adminCalls`. As séries `test:e2e:assuntos` (9 arquivos) e `test:e2e:planejamento` passam contra o gateway de verdade.
2. **P5 (limpeza e documentos) — CONCLUÍDO (2026-12-13).** O alias `assert` virou `afirmar` (17 arquivos de `src/`); `componentes.md`, `fronteira.md`, `monitoramento.md`, `consumo-do-banco.md`, `adr-por-0002`, `threat-model-auth-portal.md`, as páginas de fatia `WYDPOR-F4` e `WYDPOR-F7` (removidas em 2026-12-14; o dono é `planejamento-0.1.0/wyd-portal/docs/planos/reorganizacao-em-camadas.md`) e `wyd-portal-0.1.0.md` apontam para as camadas atuais; nenhuma página cita o caminho vivo `src/bff/dominio/`.
3. **P6 (guarda) — CONCLUÍDO (2026-12-13).** `tests/unidade/guarda.test.ts` tem 5 testes: camadas do `dominio`, IO no `dominio`, `pg`/SQL em todo `src/`, alias em inglês no `dominio` e módulo acima de 300 linhas. Reprovam com o nome do módulo.
4. **Playwright UI E2E — CONCLUÍDO (2026-12-13).** `tests/e2e/ui.spec.ts` roda por `npm run test:ui`
   (`scripts/e2e.mjs` sobe o `wyd-admin` real e o portal em `127.0.0.1:3110`): login renderiza sem URL
   interna, `/admin` sem sessão vai para `/login?next=/admin`, senha errada mostra o erro do gateway e
   as telas `/noticias`, `/rankings`, `/wydpedia`, `/atlas`, `/busca` e `/download` respondem 200 sem
   segredo no HTML. Navegador: `chromium`; dependência: `@playwright/test`. O CI instala o `chromium` e
   roda a série.
5. **Teto de 300 linhas — fechado.** O maior módulo de `src/` tem **291 linhas**
   (`aplicacao/caso_de_uso/admin.ts`); `anuncios.ts` e `leilao.ts` têm 71 e 31 linhas. A guarda de
   `tests/unidade/guarda.test.ts` reprova acima de 300.
6. **Alias de idioma — fechado.** `src/dominio/erro.ts` exporta `afirmar`; `DomainError` permanece como nome de classe do contrato interno.

### Dead code / obsoleto
- (nenhum — src/banco/, src/admin/ e src/cache/ removidos)

### Ordem de execução wyd-portal
P0 (feito ✓) → P1 (feito ✓) → P2 (feito ✓) → P3 (feito ✓) → P4 (feito ✓) → P5 (feito ✓) → P6 (feito ✓).

## Decisões dos oito planos tomadas pelo dono (2026-12-14)

O dono respondeu as oito perguntas em 2026-12-14: `LPRT-03`, `LPRT-06`, `LNET-01`, `LSIM-08`,
`LSIM-09`, `LSIM-10`, o termo do launcher e o rótulo do atalho. As sete perguntas antigas foram
refeitas no mesmo dia, e a resposta mudou em três: `LPRT-06` espera a captura antes de implementar
encoding, `LNET-01` espera a medição antes da `N3` e `LSIM-09` espera a fonte. Em `LSIM-10`, o dono
escolheu a opção B: o conteúdo entrega o divisor efetivo e o `sim` o aplica; a pergunta refeita está
no `lacunas.md` §5 do sim. A transcrição literal das sete está na §7 do checklist. A decisão de cada uma e o sistema
dono estão na tabela da §7 do [checklist](checklist-aceite-donos.md). Em 2026-12-14 o dono também
fechou `G-03` (`0.4.0`), a forma da captura (`ECAP` e peer com o 7662), a medição do net (`wyd-bots`
em loopback), a marcação por sistema e os cinco módulos de uma linha: core **A** (porta com adaptador
em memória), net **B** (remoção de `reconnect`/`routing`), server **A** (remoção de `config`/`auth`),
sim **A** (remoção de `economy`/`movement` e `fixtures` em `tests/comum/`) e bots **A** (`environment`
como porta). Cada página dona registra a resposta na §8.1; não resta pendência desse tipo. Captura e medição seguem com entrada pendente do dono, e a §9
do checklist registra o artefato e o responsável; este inventário só aponta. O total do sim é o da
§2 do `wyd-sim/lacunas.md`: 10 lacunas, 1 bloqueada, 9 fechadas. Nenhum valor, porta ou política foi escolhido no lugar do dono, e este
inventário cobre DB/admin/portal sem fechar lacuna de outro sistema.

## Prioridade global (wyd-db → wyd-admin → wyd-portal)

1. **wyd-db W0** (páginas) — CONCLUÍDO.
2. **wyd-db B2** (modelagem/integridade) — CONCLUÍDO.
3. **wyd-db B3** (série nova) — CONCLUÍDO.
4. **wyd-db B4** (seeds) — CONCLUÍDO.
5. **wyd-db B5** (segurança/docs) — CONCLUÍDO.
6. **wyd-db W5** (limpeza) — CONCLUÍDO (2026-12-13, guarda verde).
7. **wyd-admin P4** (mover SQL para wyd-db) — CONCLUÍDO.
8. **wyd-admin P5** (limpeza/docs) — CONCLUÍDO.
9. **wyd-admin P6** (guarda) — CONCLUÍDO (2026-12-13, guarda reprova acima de 300 linhas).
10. **wyd-portal P4** (gateway G1–G5) — CONCLUÍDO.
11. **wyd-portal Playwright UI E2E** — CONCLUÍDO (2026-12-13): `npm run test:ui` com `chromium`.
12. **wyd-portal P5/P6** (limpeza/docs/guarda) — CONCLUÍDO (2026-12-13).

## Verificação (2026-12-13)
- **Índice de custódia (gap 7 da auditoria) fechado.** `crates/wyd-db/migrations/0034_custodia_listing_ref.sql` cria
  `ix_market_escrow_listing_retido` em `game.market_escrow (listing_ref) WHERE state = 'retido'`; DDL em
  `ddl-confirmado.md` e páginas `migrations/0033_gateway_read_grants.md` e
  `migrations/0034_custodia_listing_ref.md`. O índice existe no banco de dev depois do `db-init` e a série
  termina em 34 arquivos naquela data (`contrato_migrations` e `runner_pg` atualizados).
- **Imagem `db-init` consertada.** O `wyd-ops/wyd-db.Dockerfile` tinha perdido o estágio `build` e não
  compilava (`--from=build` sem estágio). O estágio voltou, agora só compila `wyd-db`, com
  `OPT_LEVEL=0`/`DEBUG=0` (imagem `:dev`), e o `db-init.sh` aplica **provisionamento + migrations**;
  o seed é opcional e só o override de dev liga (`WYD_DB_SEED=1`). Build com cache: ~1min40.
- **Seeds consertados (B4).** `seeds/conteudo.sql` era a série antiga colada: os blocos `migrate:down`
  rodavam no meio do `psql -f` e apagavam a taxonomia antes do catálogo (FK `fk_item_catalog_kind`).
  O arquivo ficou só com as seções `up` (18.946 linhas). `seeds/staff.sql` usava `role = 'staff'`, que
  `ck_person_role` recusa: agora são cinco pessoas `admin`, cinco contas de jogo e a carteira de dev.
- **Testes que estavam quebrados por número fixo.** `runner_pg` esperava 38 arquivos e `content_version = 7`
  (o dado saiu da série em B3): agora espera 34 e `NULL`. O filtro do processo filho usava `--exact` com
  o nome do teste sem o módulo e rodava zero teste (código 0 no lugar de 3). `provision_pg` rodava os dois
  cenários em paralelo no mesmo cluster e falhava com `duplicate key … pg_authid_rolname_index`: agora é serial.
- **Resultado medido no banco de dev do compose (`wyd-db-1`):** `wyd-db` lib 104, contrato 17, unidade 34,
  guarda 1, sistema 60, runner 8, provision 2 e reversibilidade 3 — **todos verdes**. `wyd-admin` 114 de lib,
  23 de contrato e 3 de guarda verdes; o alvo `sistema --features pg` **não** foi exercitado (exige
  `WYD_ADMIN_TEST_URL` com o papel `wyd_admin`). `wyd-portal`: `npm run typecheck` e `npm run test:unit`
  (guarda de arquitetura, 4 testes) verdes.
- **Fechado em 2026-12-13:** P4 do `wyd-portal` (gateway central G1–G5, `pg` fora de `src/`). O nome
  `assert` foi trocado por `afirmar` em P5 (mesmo dia).

## Verificação (2026-12-13, fechamento do `wyd-admin`)
- **Alvo `--features pg` do `wyd-admin` fechado.** `wyd-ops/scripts/ci/admin-pg-local.sh` sobe o `db` do
  compose, roda o `db-init`, cria os seis papéis e dá `LOGIN` ao `wyd_admin` (`db-prepare.sh admin`),
  monta `WYD_ADMIN_TEST_URL` (superusuário, a partir do `docker compose config`, sem imprimir valor) e
  `WYD_DB_URL_ADMIN` (`wyd_admin`/`test`) e roda `cargo test -p wyd-admin --features pg --test sistema
  -- --test-threads=1`. Resultado: **87 testes, 0 falhas** (antes: 74/13, o alvo nunca tinha rodado).
- **O que estava quebrado e foi corrigido no código:** `falhar_idempotencia` não era chamada no caminho
  de registro ausente de `porta/{canal,carteira,economia}.rs`, e a reserva `in_progress` sumia no
  rollback (agora vira `failed` e commita); `kick` devolvia `SessaoNaoEncontrada` para sessão já
  liberada (`carregar_sessao` agora distingue ausente/liberada/viva → `404`/`409`); o hash do corpo era
  `sha256(trim)` em seis agregados e canônico em `conta`, então o retry de `failed` dava
  `IdempotenciaReusada` (unificado em `adaptador/postgres/resumo.rs`, canônico, com testes);
  `array_agg` sem `coalesce` em `porta/conteudo` devolvia `NULL` e o `Vec<String>` dava `ADM_INTERNAL`
  em `/items/{i}` e no armory; o `401`/`403`/`400` da borda HTTP usava `{"erro":...}` e não o envelope
  `{"error":{"code","trace_id"}}` do C4.
- **O que estava quebrado nos testes:** `conteudo.rs` gravava `content_version = 7` numa FK que aponta
  para a linha única `content_version.id = 1`; `moderacao/escrita.rs` fixava o papel `postgres` (o
  compose usa `POSTGRES_USER`) e agora deriva do DSN; `/search?q=Espada` esperava um mapa, mas o mapa é
  procurado pelo próprio nome (a asserção passou a usar `q=Destino`).
- **Teto de 300 linhas (gap 5):** fechado. O maior arquivo de `src/` tem 288 linhas
  (`autenticacao.rs`); a guarda de `wyd-db` também voltou ao verde com `resumo.rs` e `porta/economia/preco.rs`.
- **Suítes verdes medidas:** `wyd-db` lib 107, contrato 17, guarda 1, provision 2 (com `WYD_DB_TEST_URL`),
  bin 7; `wyd-admin` lib 114, contrato 23, guarda 3, sistema `--features pg` 87. `cargo check --all-targets
  -p wyd-admin` verde.
- **Alvo `papel` e aliases (2026-12-13).** `tests/sistema/papel.rs` deixou de ser esqueleto: prova
  `401`/`403` no processo real e `42501` no `DELETE` de `wyd_admin`. `AuthError`, `AuthConfig`,
  `with_token`, `verify`, `verificar_token` e `trace_id` foram removidos. Medido: lib 135, contrato 23,
  guarda 3, sistema `--features pg` **97/97**.
- **Seed `mercado.sql` idempotente (2026-12-13).** A terceira execução do `db-init` duplicava a disputa
  da transação 2 (`ux_market_dispute_aberta`). A checagem passou a considerar a disputa aberta por
  `transaction_id` e o `INSERT` ganhou `ON CONFLICT (transaction_id) WHERE state = 'aberta' DO NOTHING`.
  `make db-deploy-check`, `seeds-aceite.sh` e mais duas execuções do `db-init` passaram; o alvo
  `sistema` ainda executou o `db-init` uma quarta vez sem erro.
- **P0–P6 do plano do `wyd-admin`:** conferidos item a item; árvore-alvo completa
  (`bootstrap/dominio/aplicacao/adaptadores/infra`, sem `src/banco/`, `src/http/`, `src/parametros.rs`),
  `sqlx` só em `dev-dependencies`, módulos mortos ausentes, guarda com os três testes.

## Verificação (2026-12-13, ciclo limpo do E2E)
- **Ambiente do zero:** `docker compose down -v` (volume `wyd-pgdata` removido), `docker compose up -d --wait db`,
  `docker compose run --rm db-init` (migrate 38 aplicadas, 0 puladas; seed de dev carregado).
- **Binários:** `cargo build -p wyd-admin` e `npm run build` verdes antes das séries.
- **Séries:** `test:e2e:assuntos` 9/9 OK; `test:e2e:planejamento` com "F1–F11 OK". Nenhum estado
  pré-carregado de execução anterior.
- **Código morto removido do teste:** `tests/comum/fabrica.{mjs,ts}` (fábricas sem uso),
  `tests/integracao/dublê-leitura.ts` e `leitura.test.ts` (dublê de porta que só testava a si mesmo),
  reexport `randomUUID`/`randomBytes` e `serverLog` devolvido sem consumidor no `setup.mjs`.

## Verificação (2026-12-12)
- Build wyd-db (cargo build -p wyd-db): OK.
- Build Next.js (wyd-portal): OK.
- Typecheck (wyd-portal): OK.
- E2E wyd-portal (9 arquivos): todos OK (home, noticias, rankings, item, atlas, busca, personagem, admin, mercado).
- Planos marcados como aceito: 5 arquivos.
- Arquivo morto removido: wyd-portal/src/admin/leitura.ts.
- Debug logging removido de admin.mjs e noticias.mjs.
- Correções de idempotência em mercado.mjs e personagem.mjs.
- Mock admin armory corrigido (resolve item_catalog e skill_catalog/skill_lineage).
- next.config ganhou headers X-Robots-Tag para /personagem/*.
- W1 concluído: pg.rs dividido em 4 arquivos por agregado.

## Verificação (2026-12-13, G3 do `wyd-portal`)
- **Sessão no gateway (`G3`).** O SQL de `portal.person_session` saiu de `src/`: `POST /portal-sessions`,
  `GET|DELETE /portal-sessions/{token_hash}`, `GET|DELETE /portal-persons/{id}/sessions` e
  `DELETE /portal-persons/{id}/sessions/{session_id}` rodam no `wyd-admin`. O portal assina o cookie e
  manda o hash do `jti`; `getSession()` não abre transação.
- **Peças medidas.** SQL em `crates/wyd-db/src/adaptador/postgres/sessao_portal.rs`, porta em
  `porta/sessao_portal.rs`, domínio puro em `crates/wyd-admin/src/dominio/pessoa/sessao.rs`, rota em
  `adaptadores/entrada/http/pessoa.rs`, cliente em `wyd-portal/src/adaptadores/saida/gateway/sessoes.ts`.
  Migration `0035_sessao_portal.sql` (série em 38 arquivos; `contrato_migrations` e `runner_pg`
  atualizados).
- **Prova.** `cargo test -p wyd-admin --lib` 121; `--test contrato` 23; `--test guarda` 3; `--test sistema
  --features pg` com os 3 cenários novos de sessão; `cargo test -p wyd-db --lib` 107 e `--test contrato` 17;
  `npm run typecheck` e `npm run test:unit` (10 testes) verdes.
- **Ainda aberto em P4:** G2 (conta, CMS, configuração) e G4 (mercado). `grep 'pg'` em `src/` continua
  encontrando `auth/auth.ts`, `aplicacao/caso_de_uso/{conta,cms,admin}.ts`, `aplicacao/caso_de_uso/mercado/*`
  e `/api/health/route.ts`.

## Aberto
- **Playwright UI E2E (wyd-portal)** — CONCLUÍDO (2026-12-13); ver a seção abaixo. A `P7` de
  2026-12-14 provou o caminho no navegador contra o Compose em `127.0.0.1:3000`.
- **Consultas do admin/portal sem `EXPLAIN` novo** — CONCLUÍDO (2026-12-13): 67 leituras medidas,
  0 falhas, nenhum índice novo necessário; ver a seção de fechamento do `wyd-db`.
- **Itens históricos** sobre `psql` ausente, `provision` com papéis residuais e teto de 300 linhas
  foram resolvidos em 2026-12-13 (ver a revisão abaixo) e não são mais gap.

## Revisão dos três planejamentos (2026-12-13)
- **Contradição resolvida no estado das páginas.** A `proposta-reorganizacao-em-camadas.md` do
  `wyd-db` dizia "W5 pendente" e "falta o aceite" com a página já `aceito`; o plano do `wyd-admin`
  dizia `P0`–`P6` concluídos e, em §10, "falta o aceite". Naquela data, os três planos passaram a
  marcar §10/§12 como histórico fechado. O plano do `wyd-portal` foi consolidado de novo em
  2026-12-14, foi aceito e a `P7` executada; ver a seção do portal acima.
- **Contagem de migrations.** A série tem **38 arquivos** (`0001`–`0038`, o último
  `0038_market_listing_vendedor_criado.sql`). As frases "série termina em 34" e "39 arquivos" ficam
  corrigidas por esta seção; `contrato_migrations` e `runner_pg` já esperam 38.
- **Documentação da `0039`.** O `migrations-checklist.md` registra `0033_gateway_read_grants.sql`
  como `concluída`, com página própria; não é mais pendência.
- **Guarda do `wyd-db` estava vermelha.** `adaptador/postgres/portal/auth.rs` tinha 306 linhas e
  reprovava `src_nenhum_arquivo_acima_de_300_linhas`. As funções de login saíram para
  `portal/login.rs`; `auth.rs` ficou com 199 linhas e a guarda passou.
- **Guarda do `wyd-admin` não reprovava.** O teste de 300 linhas só imprimia a lista. Passou a usar
  `assert!`, e os três módulos acima do teto foram divididos: `dominio/portal/rota.rs` (359) +
  `rotulo.rs`, `http/rotas/mod.rs` (345) + `catalogo.rs` e `http/portal/mercado.rs` (321) +
  `mercado/escrita.rs`.
- **Medido depois da divisão:** `cargo test -p wyd-db --test guarda` **1/1**; `-p wyd-admin --test
  guarda` **3/3**; `-p wyd-admin --lib` **135/135**; `-p wyd-db --lib` **107/107**; `cargo check -p
  wyd-admin -p wyd-db` verde. O maior módulo de `src/` do `wyd-db` tem 300 linhas e o do `wyd-admin`
  tem 290 (`despacho.rs`).
- **Playwright UI E2E — CONCLUÍDO (2026-12-13).** `npm run test:ui` sobe o ambiente e roda
  `tests/e2e/ui.spec.ts` (4 testes); `npx playwright test --list` confirma os 4 e o CI ganhou o passo
  com `chromium`. Não foi executado neste WSL: o `dockerd` continua em `activating` com
  `status=1/FAILURE`.
- **EXPLAIN fechado:** 67 leituras distintas medidas, 0 falhas de `PREPARE`/`EXPLAIN` e nenhum
  índice novo necessário.

## Verificação (2026-12-13, P5/P6 do `wyd-portal`)
- **P5 — alias.** `assert` virou `afirmar` em `src/dominio/erro.ts` e nos módulos que o importavam;
  `grep -rn '\bassert\b' wyd-portal/src` = 0. `DomainError` fica como nome da classe de erro interna.
- **P5 — documentos.** `componentes.md` (camadas, tabela e árvore), `fronteira.md` (C4 e cliente real),
  `monitoramento.md`, `consumo-do-banco.md`, `adr-por-0002` (quatro pontos), `threat-model-auth-portal.md`,
  as páginas de fatia `WYDPOR-F4` e `WYDPOR-F7` (removidas em 2026-12-14; o dono é o plano de
  camadas do `wyd-portal`), `wyd-portal-0.1.0.md` e o plano de reorganização apontam para
  `src/dominio`, `src/aplicacao`, `src/adaptadores` e `src/bootstrap`. `grep -rn 'src/bff'` nas pastas de
  documentação e em `wyd-portal` = 0.
- **P6 — guarda.** `tests/unidade/guarda.test.ts` tem 5 testes: import de camada no `dominio`; IO
  (`fetch`, `node:fs|http|https|net|dns`) no `dominio`; `pg`, `new Pool(`, `.query(` e `@/banco` em todo
  `src/`; alias em inglês no `dominio`; módulo acima de 300 linhas. Cada um reprova com `arquivo: motivo`.
- **Medido.** `npx tsc --noEmit` verde; `npx vitest run tests/unidade` **11/11** (5 de guarda + 6 de
  gateway); `npx biome check src tests` código 0. `tests/comum/setup.mjs` perdeu o parâmetro `adminPort`
  sem uso.
- **Não medido.** As séries E2E não rodaram nesta rodada: o `docker.service` do WSL ficou em
  `activating (auto-restart-queued)` com `dockerd` em `status=1/FAILURE` depois de um reinício do WSL.
  A última passagem limpa das duas séries é de 2026-12-13, antes desta mudança (9/9 e F1–F11); o rename
  é de identificador e o `typecheck` cobre os imports.

## Verificação (2026-12-13, dados de domínio dos seeds)
- **Linhagens corrigidas.** Cinco personagens tinham linhagem de outra classe. Agora todo
  `character_lineage` existe em `skill_catalog` para a classe: TK em `magic_sword`, Foema em
  `black_magic`/`special_magic`, BeastMaster em `nature` e Huntress em `survival`. Consulta de
  inconsistência: 0 linhas.
- **Kits corrigidos.** Os cinco mortais usam equipamento inicial de `req_level = 0` (com o Arco Divino
  para a Caçadora de nível 250); os cinco GMs mantêm o conjunto Mortal/Anct de nível 400. Consulta de
  item com `req_level > character.level`: 0 linhas.
- **Disputa do mercado coerente.** O anúncio 1103 declara refino 11 e a custódia registra o item real
  com refino 10, que é a diferença descrita na disputa. Antes os dois lados eram 11.
- **Nomes corrigidos.** `Boas_de_Guarda(R)` virou `Botas_de_Guarda(R)` e
  `Calça_de_de_Esqueleto_Arq` virou `Calça_de_Esqueleto_Arq`.
- **Deploy do zero.** `make db-deploy-check` recriou o volume, aplicou 38 migrations e os sete seeds,
  confirmou 2 pessoas, 6 contas, 10 personagens, 10 anúncios, 10 custódias, 6 carteiras de mercado e 5
  de jogo, sem órfãos, e autenticou `admin1@wyd.local` com a senha do `.env`; `/admin` respondeu 200.
- **Medido.** `cargo test -p wyd-db --lib` 107, `--test contrato` 17, `--test guarda` 1;
  `cargo test -p wyd-admin --lib` 135, `--test contrato` 23, `--test guarda` 3; portal `typecheck` e
  `test:unit` 11/11. `seeds-aceite.sh` passou com 7 consultas em 0 e contagens estáveis.
- **Contagens reconciliadas.** 3.220 itens, 154 skills, 52 regiões, 6.111 NPCs, **6.704** linhas de
  `npc_shop_item` e **159** de `level_item`. A fonte correta é o seed carregado, provado por
  `crates/wyd-db/tests/sistema/seeds_pg.rs`. O insumo `seed_npc_shop_item` tem **6.706**: as 2 linhas
  com `item_index` negativo (`-25426`) são recusadas por `ck_npc_shop_item_item`. O insumo
  `LevelItem.txt` tem **161**: as 2 do item 3751 ficam fora porque o slot está vazio no cliente
  (o antigo `0020-seed-world` saiu da série em `B3` e o dado vive em `crates/wyd-db/seeds/conteudo.sql`;
  a medição está em `planejamento-0.1.0/wyd-db/docs/planos/registro-de-execucao.md` §3). `wyd/itens.md`, `wyd/economia.md` e
  `wyd/progressao.md` foram alinhados a 6.704/159.
- **Perfil e consentimento preenchidos (2026-12-13).** `portal.person_profile` tem 2 linhas:
  `admin1@wyd.local` = "Admin WYD" e `teste01@teste.invalid` = "Aprendiz de Teste".
  `portal.person_consent` tem 4 linhas vivas: `terms` e `privacy`, versão `2026-12-03`, para as duas
  pessoas. É a mesma versão padrão do portal (`TERMS_VERSION`). Marketing fica fora porque o fluxo de
  cadastro não o coleta. A segunda execução dos seeds mantém 2 perfis e 4 consentimentos.
- **Carteira de jogo.** `game.account_wallet` tem 5 linhas (staff); `teste01` não tem carteira de
  conta. O fluxo do portal não exige essa carteira; fica como decisão de seed de dev.
- **Idempotência em banco parcial (2026-12-13).** `dev.sql` e `staff.sql` saíram de trás do marcador
  de conteúdo e rodam sempre. `mercado.sql` remove anúncio/custódia/lance/transação órfão e repõe
  custódia por anúncio; `admin.sql` e `portal.sql` completam auditoria, login, configuração,
  loja de doação e recompensa por chave natural, não por tabela vazia. O seed de referência só é
  pulado quando `content_version` **ou** `item_catalog` já existe.
- **Prova da idempotência.** Na mesma base semeada, o segundo `db-init` deu `0` migration aplicada,
  `38` puladas e as contagens não mudaram: pessoas 2, contas 6, personagens 10, anúncios 10,
  custódias 10, carteiras 6, extrato 13, lances 8, transações 3, notificações 6, reputação 6 e
  auditoria 33. Com mercado e auditoria truncados, o `db-init` seguinte voltou às mesmas contagens.
  Apagando a conta `admin4` (e as dependências), `staff.sql` e `personagens.sql` repuseram a conta,
  o personagem, 10 anúncios, 10 custódias e a auditoria, sem linha duplicada.
- **Índice do vendedor (2026-12-13).** A consulta `meus` de `portal/mercado/leitura.rs` foi medida
  com 5.000 anúncios sintéticos: `Seq Scan` de 5.000 linhas e `Sort` em 4,354 ms; depois do índice
  `(seller_account_id, created_at DESC)`, `Bitmap Index Scan` de 835 linhas em 2,799 ms. A migration
  `0038_market_listing_vendedor_criado.sql` é o 38º arquivo da série e o `down` remove o índice.

### Próximos passos medidos
1. **EXPLAIN das leituras restantes do admin/portal (§4.4) — CONCLUÍDO (2026-12-13).**
   `explain_cobertura.py` mediu 67 leituras distintas, sem falha de `PREPARE`/`EXPLAIN`; a `meus` já
   tem índice e nenhuma leitura passou de 2 ms.
2. **Rodada E2E limpa** — subir do zero, rodar `test:e2e:assuntos` (9 arquivos) e
   `test:e2e:planejamento` (F1–F11), e repetir com `WYD_ADMIN_ACCOUNTS` de tamanho diferente de
   cinco. Dimensionamento: **2–3 h**, incluindo a variante de lista.
3. **Plano de testes e cobertura de 85% do `wyd-portal`** — `tests/integracao/` e
   `tests/acessibilidade/` ainda têm só `.gitkeep`, e não há job de cobertura. Dimensionamento:
   **2–4 dias** para escrever os testes, medir a linha de base e ligar o job.
4. **Carteira de jogo de `teste01`** — decisão do dono: o fluxo do portal não exige
   `game.account_wallet`, e a linha continua vazia; se preencher, ajustar o seed e o teste de aceite.
   Dimensionamento: **30 min** de decisão + **1 h** de seed/teste.
5. **`wyd-server` no Compose** — o `wyd-ops/wyd-server.Dockerfile` é um crate só, com três
   binários (`wyd-server`, `wyd-capture-endpoint`, `wyd-peer-a1`), e não é o `wyd-admin`; o nome fica
   `server`. O serviço ainda não está no stack: `main.rs` espera dois processos de canal com
   identidades diferentes, e o login CPSock precisa de arquivo de contas. Dimensionamento: **2–3 h**
   para decidir perfis, copiar as contas e provar as duas sondas.
