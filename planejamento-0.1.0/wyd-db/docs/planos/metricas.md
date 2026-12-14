> Pergunta: "quanto do planejamento do `wyd-db` está pronto, com que número medido e quem é o dono de cada valor?"
> Público: produto/gestão, arquitetura, QA e quem acompanha o fechamento da documentação
> Dono: equipe do `wyd-db`
> Base: `wyd-db-0.1.0.md` §6.9 e §10; `lacunas.md` `M20`; `proposta-paginas.md` §2–§6; domínio `censos` e `contagens` de `wyd-ops/src/wyd_ops/gate`
> Revisado em: 2026-12-02; testes e migrations remedidos em 2026-12-04

**Estado:** proposto (2026-11-29) — primeira escrita com número medido; o aceite é do dono.

> **Números congelados em 2026-12-14.** Os domínios `censos`, `contagens` e `capacidades` do gate foram
> aposentados nesta data por decisão do dono (`LIMPEZA-2026-12-14.md` §5). Os valores de §2 são o
> registro da medição de 2026-11-29/12-04 e não são mais reproduzíveis pelo comando citado; quem
> precisar do número de hoje mede com o `find` da própria linha.

# `wyd-db` — métrica do planejamento

Esta página responde uma pergunta só: **quanto do planejamento do `wyd-db` está pronto**, com o número
medido, o comando que o produz e a data. Ela não mede produção: volume, latência em volume de produção e
custo continuam **não medidos** e dependem de `M20` (execução da série em ambiente real e uma sessão de
medição), não de uma decisão pendente. O bloqueio que impedia escrevê-la era a falta de medição das páginas; esse número
existe desde 2026-11-29 e está em §2.

## 1. O que esta página mede e o que ela não mede

| Mede | Não mede |
|---|---|
| páginas autorais de `docs/` escritas contra o teto aprovado | volume por tabela, bytes, taxa de crescimento, `vacuum`, latência em produção (`M20`) |
| tabelas com DDL e página (109) | cobertura por linha de código ou percentual de teste |
| migrations escritas contra as planejadas | custo de infraestrutura, RPO/RTO (`OPS-04`) |
| atos de aceite, páginas `aceito`, células `Teste` pendentes | tráfego, audiência e uso do portal |
| capacidades cobertas por teste executado | qualidade do texto: forma e veredito são de `convencoes.md` |

**Dono de valor que não é desta página:** o censo do **site** (páginas montadas e fontes por estado) é de
`wyd-docs/wyd-docs-0.1.0.md` §9.1 e do domínio `contagens` do gate; esta página não repete a série. O
estado de cada lacuna é de `lacunas.md`; o inventário de issues, de
`wyd-ops/docs/github-mapping.md` §7.

## 2. Painel medido em 2026-11-29 (`V`)

Todas as linhas seguem o mesmo formato: o número, o comando e o dono. Comando executado na raiz do
repositório, em 2026-11-29. As linhas cujo dono era o gate usavam o comando único
`uv run --project wyd-ops wyd-ops gate fast --root. --json`, que imprimia `domains[]` com `censos`,
`contagens` e `capacidades` — domínios aposentados em 2026-12-14.

| Área | Número | Comando | Dono do valor |
|---|---:|---|---|
| páginas autorais de `docs/` com corpo (site + planejamento) | **147** (2026-12-04) | `find wyd-docs/docs/sistemas/wyd-db planejamento-0.1.0/wyd-db/docs -name '*.md' -not -path '*/gerado/*' \| grep -v '/proposta-' \| wc -l` | esta página |
| páginas totais em `docs/` (com propostas e `gerado/`) | **260** (2026-12-04) | `find wyd-docs/docs/sistemas/wyd-db planejamento-0.1.0/wyd-db/docs -name '*.md' \| wc -l` | esta página |
| teto autoral aprovado | **144** | `wyd-db-0.1.0.md` §4 (teto; não é medição) | plano diretor |
| páginas do teto escritas | **144 de 144** | §3 desta página | esta página |
| páginas em `docs/planos/` | **10 de 10** | `find planejamento-0.1.0/wyd-db/docs/planos -name '*.md' \| wc -l` | esta página |
| páginas de `dicionario-dados/` (autorais) | **22** | `find wyd-docs/docs/sistemas/wyd-db/dicionario-dados -maxdepth 1 -name '*.md' \| wc -l` | esta página |
| tabelas com DDL e página | **109** | domínio `contagens` do gate: `Tab.` 109, `DDL` 109 | `plano-migrations.md` §3 |
| migrations escritas | **35 `.sql` de 35 planejadas** | `find crates/wyd-db/migrations -name '*.sql' \| wc -l` | `plano-migrations.md` §3 |
| páginas em `migrations/` | **37** (35 migrations + `index` + `serie-e-regras`) | `find planejamento-0.1.0/wyd-db/migrations -maxdepth 1 -name '*.md' \| wc -l` | esta página |
| páginas em `src/` | **43 de 59** | `find planejamento-0.1.0/wyd-db/src -name '*.md' \| wc -l` | esta página |
| arquivos `.rs` no crate | **48** (2026-12-04) | `find crates/wyd-db/src -name '*.rs' \| wc -l` | esta página |
| páginas em `specs/` | **13 de 13** | `find planejamento-0.1.0/wyd-db/specs -name '*.md' \| wc -l` | esta página |
| alvos de teste declarados | **10** (2026-12-04) | `grep -c '\[\[test\]\]' crates/wyd-db/Cargo.toml` | `Cargo.toml` |
| testes na lib | ver `ajustes-devops.md` §5.6 | `cargo test --manifest-path crates/wyd-db/Cargo.toml --lib` | esta página |
| testes de contrato sem banco | ver `ajustes-devops.md` §5.6 | `cargo test --manifest-path crates/wyd-db/Cargo.toml --test contrato` | esta página |
| atos de aceite | **139** (138 `docs/` + 1 `migrations/`) | `uv run --project wyd-ops wyd-ops gate fast --root. --json` (domínio `censos`, 2026-11-29) | `pendencias-de-fechamento.md` §6.6.31 |
| páginas `aceito` | **86** (`docs` 7, `migrations` 29, `src` 37, `tests` 13) | `uv run --project wyd-ops wyd-ops gate fast --root. --json` (domínio `censos`, 2026-11-29) | esta página |
| células `Teste` pendentes | **24** | `uv run --project wyd-ops wyd-ops gate fast --root. --json` (domínio `censos`, 2026-11-29) | `specs/rastreabilidade.md` §1 |
| `Q-BLK` abertas | **0** | `uv run --project wyd-ops wyd-ops gate fast --root. --json` (domínio `censos`, 2026-11-29) | `pendencias-de-fechamento.md` |
| capacidades cobertas por teste executado | **27 de 39** (2026-12-02) | `uv run --project wyd-ops wyd-ops gate fast --root. --json` (domínio `capacidades`, 2026-11-29); `specs/regras/capacidades.md` §7 | `specs/regras/capacidades.md` |
| lacunas do sistema bloqueadas | **3** (`A11`, `A20`, `M21`) | `grep -cE '^\| \*\*(A11\|A20\|M21)\*\*' planejamento-0.1.0/wyd-db/lacunas.md` (2026-11-29) | `lacunas.md` |

O gate que confere os valores com dono fora desta página é `make gate-fast` (`uv run --project wyd-ops wyd-ops gate fast --root.`); o `--json` imprime `domains[]` com `censos`, `contagens` e `capacidades`.

## 3. Fórmula do percentual

O percentual de prontidão **do planejamento** é páginas do teto escritas ÷ teto autoral aprovado:

- **144 ÷ 144 = 100%** em 2026-11-29 — todas as páginas do teto existem com corpo, inclusive esta.

Duas ressalvas que impedem ler 100% como "release pronta":

1. o teto é de **páginas**, não de aceite: 86 páginas estão `aceito` e as demais seguem `proposto`, com o
   aceite página a página em `pendencias-de-fechamento.md`;
2. a **cobertura funcional** é outra matriz e está em **27 de 39** capacidades — 26 cobertas por teste
   executado, 13 restantes, dono `specs/regras/capacidades.md` §7. Percentual de página não mede capacidade.

**Não existe percentual único de projeto.** Quem citar "pronto" sem dizer qual das duas frações está
usando está errado por construção (`wyd-db-0.1.0.md` §3, regra 1).

## 4. O que a métrica não mede

- **Latência:** a leitura de personagem **foi medida em volume de teste** em 2026-12-02 (`CAP-38`: 1 conta
  e 1 personagem, 200 leituras depois de 20 de aquecimento; o p95 e o comando estão em
  [`specs/alvos/sistema-pg.md`](../../specs/alvos/sistema-pg.md) §2, dono do número). O que continua
  **não medido** é latência em **volume de produção**: o plano de execução e os índices mudam com o volume,
  e o número de teste não é estimativa para ele nem teto (`RNF-DB-004` segue sem limiar aprovado).
- **Produção:** volume por tabela, bytes por linha, taxa de crescimento e `vacuum` continuam **não
  medidos** (`M20`); `retencao-e-capacidade.md` declara cada um como não medido e não estima por analogia
  com o legado.
- **Custo e operação:** RPO/RTO, provedor e backup dependem de `OPS-04`, que é decisão e execução do dono.
- **Qualidade:** cobertura por linha, tempo de execução e custo por alvo não entram; a regra é por
  capacidade (`plano-de-testes.md` §6).
- **Site:** páginas montadas e censo por estado são de `wyd-docs-0.1.0.md` §9.1; esta página só aponta.

## 5. Quando e como atualizar

1. O número muda por **medição**: rode o comando da linha, atualize o valor e a data em §2, na mesma
   entrega que mudou a árvore.
2. Valor que outro documento já é dono (tabelas, capacidades, site, issues) não é recalculado aqui: a
   linha cita o dono e o comando do dono.
3. O percentual de §3 só muda quando o teto muda por decisão registrada (`D-8`) ou quando uma página do
   teto nasce; página fora do teto, como `modulos.md` e `arquitetura/decisoes-do-plano.md`, entra na contagem de arquivos, não na fração.
4. O gate reprova quando a contagem citada diverge do medido; a correção é a página, nunca o gate.
