> Pergunta: "como provamos o `wyd-db` e quando a `0.1.0` pode sair?"
> Público: QA, desenvolvedor, arquiteto e operação
> Dono: equipe do `wyd-db`
> Base: `wyd-db-0.1.0.md` §6.17 e §6.9; `plano-migrations.md` §7; `docs/guia-teste/`; `plano-de-qualidade-e-gates.md`
> Revisado em: 2026-12-22; adaptador C4 e seeds medidos em 2026-12-17; recorte de mapas/rotas medido em 2026-12-22

**Estado:** proposto (2026-11-22)

O plano de testes define **o que precisa ser provado**, em qual alvo e com qual dado. Ele não inventa
capacidade: a matriz `CAP-nn` está escrita fora do site, em `specs/regras/capacidades.md` — **39**
capacidades, **20** cobertas por teste executado (2026-11-27) —, e esta página aponta para ela em vez de
repetir. A suíte roda em **6** alvos declarados no `Cargo.toml` — **testes de sistema (13
`sistema_pg`, 7 `runner_pg`, 3 `reversibilidade_pg`) e **13** de contrato (9 `contrato_migrations`, 1
`contrato_api_migrate`, 3 `contrato_api_provision`), medidos em 2026-11-29. A matriz existe como
planejamento e a cobertura é medida por execução, o que muda a natureza da lacuna: o critério 6 deixou
de ser "matriz ausente" e passou a ser "matriz preenchida, teste não escrito". O critério de saída só vale quando o alvo existir e produzir evidência; "não rodou" não é
verde.

## 1. Escopo

| Entra | Não entra |
|---|---|
| forma da série e do catálogo, sem banco | teste de balanceamento ou regra de jogo |
| comportamento contra PostgreSQL 17 real | teste de interface do portal ou do cliente |
| isolamento por papel e por sessão | carga, stress e capacidade sem volume medido |
| ciclo `up` → `down` → `up` | ETL da base referência |
| contrato do runner com portas falsas | CI real, enquanto o workflow não existir |

## 2. Alvos planejados

| Alvo | O que prova | Precisa de banco | Fonte |
|---|---|---|---|
| `contrato_catalogo` | o documento de catálogo e a série descrevem as mesmas tabelas | não | `guia-teste/testes-de-contrato.md` |
| `contrato_migrations` | série contígua, `down` completo, FK para o futuro, seed fora de ordem, constraint anônima e tipo proibido | não | `guia-teste/testes-de-contrato.md` |
| `sistema_pg` | aplicação, reaplicação, drift, ciclo de `down`, lock e concorrência | sim | `guia-teste/testes-de-sistema.md` |
| `sistema_sessoes` | `permission denied` por papel e leitura cruzada só por view | sim | `guia-teste/testes-de-sistema.md` |
| `sistema_stack_caps` | a matriz de capacidades e o anti-skip | sim | `specs/regras/capacidades.md` |

Os cinco nomes são os de `wyd-db-0.1.0.md` §6.17. O `Cargo.toml` declara **6** alvos — `sistema_pg`,
`reversibilidade_pg`, `runner_pg`, `contrato_migrations`, `contrato_api_migrate` e `contrato_api_provision` —;
dos cinco nomes da tabela, só `sistema_pg` e `contrato_migrations` têm arquivo (medido em 2026-11-29).
A coluna “precisa de banco” separa o que pode rodar sem PostgreSQL do que exige um banco descartável.

**Medido em 2026-12-17 (`V`):** o alvo `sistema` (`tests/sistema.rs`, 7 assuntos em `tests/sistema/`) fechou **73 testes verdes, 0 falhas** em PostgreSQL 17 descartável com a série de 39 migrations e os sete seeds carregados na ordem do `db-init` (`conteudo.sql`, `dev.sql`, `staff.sql`, `portal.sql`, `personagens.sql`, `mercado.sql`, `admin.sql`), incluindo **13 cenários** do adaptador `CoreRepository` em `tests/sistema/core_repository.rs` e os 6 testes `seeds_pg`; os cenários cobrem leituras e ausência, login ativo/caixa/espaços/conta fechada, casos de uso do core, canal zero/inexistente e conta inválida, UoW com duas sessões, rollback total, recusas de seleção, posição fora de faixa/excluída/sessão liberada, liberação idempotente, checkpoint gravando a posição do personagem selecionado e o handoff atômico `OpenSessionWithHandoff` com replay, rollback, limpeza por `expires_at` e concorrência. A opção A da `Q-CORE-5` substituiu os cenários de devolução por esse fluxo transacional. O crate declara `wyd-core` para implementar a porta C4; `cargo test -p wyd-db --lib` fechou **121 testes**.

**Medido em 2026-12-22 (`V`):** com o seed de mapas/rotas, `WYD_DB_TEST_URL=... cargo test -p wyd-db --test sistema` fechou **75 testes verdes, 0 falhas** em PostgreSQL 17 descartável com a série `0001`–`0039` e `conteudo.sql` (os outros seis seeds não foram reaplicados nesta rodada); são **7** testes `seeds_pg`, incluindo o novo `mapas_e_rotas_tem_o_recorte_medido` (1 mapa `Armia`, 2 rotas `0→0` recíprocas), e o total inclui os cenários do `CoreRepository`, requisitos, sessões e capacidades. `cargo test -p wyd-db --lib` fechou **122 testes**; `content_source` tem 14 linhas e `content_version = 8`.

## 3. Matriz capacidade × alvo

A matriz `CAP-nn → alvo → cenário → requisito` existe em `specs/regras/capacidades.md`, fora do site por
não ser publicada: **39** capacidades, **7** alvos na matriz (a suíte planejada tem **9**: 6 com arquivo no
`Cargo.toml` e 3 sem), **20** cobertas por teste executado. Ela não é copiada
nem substituída por uma tabela paralela aqui — esta página é dona da **estratégia**, a matriz é dona da
**capacidade**. Cada capacidade nova entra na matriz e ganha alvo antes de o teste ser aceito. A regra de
cobertura continua a de [`../guia-teste/gates-e-anti-skip.md`](../../../../wyd-docs/docs/sistemas/wyd-db/guia-teste/gates-e-anti-skip.md):
nenhum teste sem capacidade, nenhuma capacidade sem teste.

## 4. Dado e ambiente

| Item | Regra |
|---|---|
| banco sem PostgreSQL | contrato lê a série como texto e não abre conexão |
| banco real | PostgreSQL 17 descartável; DSN em `WYD_DB_TEST_URL` |
| isolamento | cada teste usa chave própria e limpa o que criou; nada de estado global |
| dado de conteúdo | fixture explícita; seed de desenvolvimento não é dado de produção |
| segredo | nenhum valor real em fixture, log ou snapshot |
| id | nada de id mágico; a factory devolve o identificador criado |

O DSN de teste é o único ambiente que o alvo de sistema lê; a lista completa de variáveis por papel
está em `src/provision/spec.md` §3, e o guia não a duplica.

## 5. Critério de saída da `0.1.0`

1. `contrato_migrations` **e** `contrato_catalogo` passam na série viva — hoje só o primeiro roda, e
   `CAP-01` reprova na série viva com seis furos (`specs/alvos/contrato-migrations.md` §1).
2. `sistema_pg` prova aplicar, reaplicar, detectar drift e desfazer até zero.
3. `sistema_sessoes` prova a fronteira de escrita e a leitura por view.
4. Nenhum `SKIP`, `#[ignore]` novo ou filtro silencioso no caminho de aceite.
5. O corte vertical de `plano-migrations.md` §3.2 passa com o cliente 7662 (evidência manual datada).
6. A matriz `CAP-nn` está preenchida e cada capacidade aponta alvo e cenário — ou a lacuna está
   declarada no relatório de saída.

Os itens 1–3 e 5 não podem ser marcados sem a suíte e a série. O item 6 tem a primeira metade cumprida: a
matriz está preenchida com **39** capacidades e **20** cobertas (2026-11-27), e o que falta são as 19
restantes. O que o
plano **não** mede é cobertura por linha, tempo de execução ou custo por alvo.

## 6. O que este plano não cobre

- **Teste de carga, stress e capacidade:** não há volume nem limiar aprovado.
- **Teste de interface e E2E:** pertencem aos sistemas consumidores, não ao crate.
- **CI real:** é de `../../../wyd-ops/docs/devops/index.md`, implementado em F0+F1 (2026-11-26); o
  verificação local de docs não substitui teste do crate.
- **Cobertura percentual:** a regra de aceite é por capacidade, não por linha; o percentual existe só como **piso bloqueante** do CI, não como prova de capacidade.

## CI, cobertura e monitoramento

- **CI:** o job `clippy+unit` de `.github/workflows/ci.yml` roda `cargo fmt --manifest-path crates/wyd-db/Cargo.toml -- --check`, `cargo clippy --manifest-path crates/wyd-db/Cargo.toml --all-targets -- -D warnings` e `cargo test --manifest-path crates/wyd-db/Cargo.toml --lib --test contrato`; os três alvos PostgreSQL são do job `pg` e o `cargo deny check` é do job `audit e deny`. O PR para `develop` e `main` só passa com os checks verdes.
- **Cobertura:** o job `coverage-db` mede todos os alvos com PostgreSQL 17 e aplica `cargo llvm-cov report --fail-under-lines 85` sobre o código de produção de `crates/wyd-db/src` — `bin/` e `tests/` fora, no passo do relatório; medição de 2026-12-07, com o job executado do zero: **88,28%** de linha (2320 de 2628). A cobertura de linha não substitui os comportamentos listados acima e `#[ignore]` exige issue dona e prazo.
- **Monitoramento:** Pool em uso, latência por consulta, conexões esperando, locks, tamanho e crescimento por tabela, além do ledger de migrations. Log sem DSN, SQL de jogador ou payload; alerta de pool esgotado e migration divergente.
- **Critério verificável:** o comando de teste e a verificação de documentação exit 0; nenhuma falha é mascarada por `| tail`, `--no-fail-fast` ou `SKIP` silencioso.
