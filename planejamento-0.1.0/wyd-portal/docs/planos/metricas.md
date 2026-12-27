> Pergunta: "quanto do planejamento do `wyd-portal` está escrito e o que existe do site hoje?"
> Público: produto/gestão, arquitetura, `wyd-portal` e quem acompanha o fechamento
> Dono: equipe do `wyd-portal`
> Base: `docs/planos/plano-de-testes.md`; `lacunas.md`; `wyd-portal/package.json`; `wyd-portal/src/`
> Revisado em: 2026-12-27

**Estado:** vigente (2026-12-27); números remedidos em 2026-12-27 (`V`) após os testes de interação com `jsdom` (129 arquivos em `src/`, 33 em `tests/`, 114 testes verdes em 13 arquivos; cobertura de linha 99,07%).

# `wyd-portal` — métrica do planejamento

Esta página mede **planejamento e implementação** do portal: páginas da árvore `docs/`, planos,
roadmap e o que existe em `wyd-portal/`. Não mede tráfego, audiência nem qualidade das telas.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e por pasta | cobertura de linha das telas e das rotas |
| arquivos de `src/` e do pacote versionado | latência, acessibilidade e usabilidade |
| rotas de página e de API realizadas | custódia real do `wyd-admin` e carga de 10 mil anúncios |
| estado das lacunas do sistema | tráfego, audiência e uso |

## 2. Painel medido em 2026-12-18 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas publicadas do sistema | **8** | `find wyd-docs/docs/sistemas/wyd-portal -name '*.md' \| wc -l` |
| páginas em `docs/` (planejamento + publicadas) | **18** | 10 em `planejamento-0.1.0/wyd-portal/docs` + 8 em `wyd-docs/docs/sistemas/wyd-portal` |
| páginas em `docs/planos/` | **3** | `find planejamento-0.1.0/wyd-portal/docs/planos -name '*.md' \| wc -l` (`reorganizacao-em-camadas.md`, `metricas.md`, `plano-de-testes.md`) |
| páginas em `docs/roadmap/` | **0** — as 13 saíram em 2026-12-14 (`o corte documental` §8.19) | — |
| arquivos em `wyd-portal/src/` | **129** | `find wyd-portal/src -type f \| wc -l` |
| arquivos versionados do portal | **163** | `git ls-files wyd-portal \| wc -l` (`V`, 2026-12-27; mais 11 arquivos novos de teste/helper ainda não versionados no working tree) |
| arquivos em `wyd-portal/tests/` | **33** | `find wyd-portal/tests -type f \| wc -l` (inclui 3 `.gitkeep`; `V`, 2026-12-27) |
| testes unitários verdes | **59** em 7 arquivos | `make next-test-unit` (`guarda` 5, `gateway-sessoes` 7, `gateway-http` 13, `password` 2, `dominio-auth` 12, `adaptadores` 10, `casos-de-uso` 10; `V`, 2026-12-26) |
| testes de integração verdes | **30** em 4 arquivos | `make next-test-integration` (`rotas-auth` 5, `rotas-conta-admin` 6, `rotas-mercado` 4, `paginas` 15; `V`, 2026-12-26) |
| testes de interação verdes | **15** em 1 arquivo | `tests/interacao/componentes-cliente.test.tsx` em `jsdom` 31.3.0 (dentro dos 114 do `make next-cov`; `V`, 2026-12-27) |
| testes de acessibilidade verdes | **10** em 1 arquivo | `tests/acessibilidade/acessibilidade.test.tsx` (dentro dos 114 do `make next-cov`; `V`, 2026-12-27) |
| cobertura de linha do portal | **99,07%** (1.399/1.412) | `make next-cov` / `npm run test:cov` (114 testes, 13 arquivos; `V`, 2026-12-27) |
| arquivos de E2E em `tests/e2e/` | **13** | `find wyd-portal/tests/e2e -type f \| wc -l` |
| páginas Next.js | **19** | `find wyd-portal/src/app -name 'page.tsx' \| wc -l` |
| rotas de API | **22** | `find wyd-portal/src/app/api -name 'route.ts' \| wc -l` |

`tests/e2e/planejamento.mjs` cobre F1–F11 e passou contra PostgreSQL real em 2026-12-04 (`V`; sobe
`next start` e o `wyd-admin` real). Desde 2026-12-13 há teste de navegador em `tests/e2e/ui.spec.ts`
(`npm run test:ui`); os testes de unidade, integração e contrato foram organizados nas fases `P1`–`P6`
do plano de camadas (`tests/unidade/`, `tests/integracao/`, `tests/contrato/`), e E2E/UI seguem em
`tests/e2e/` (`V`, 2026-12-17).

As rotas realizadas e as divergências com o contrato de 50 rotas estão em
`wyd-docs/docs/sistemas/wyd-portal/arquitetura/rotas-e-permissoes.md` §7. O `package.json` declara
`dev`, `build`, `start`, `typecheck`, `lint`, `lint:ci`, `format`, `format:check`, `test`, `test:unit`,
`test:integration`, `test:cov`, `test:contrato:abuso`, `test:e2e`, `test:e2e:planejamento`,
`test:e2e:fronteira`, `test:ui` e `test:smoke` (`V`, 2026-12-18).

## 3. O que a métrica não mede

- **Cobertura de linha do portal:** `make next-cov` mede **99,07% de linha** (1.399/1.412), acima da
  meta de 85% (`RNF-POR-006`), com 114 testes verdes (59 unitários, 15 de interação em `jsdom`,
  30 de integração e 10 de acessibilidade); não há job de cobertura no CI. Limites: os handlers de
  `submit`/`click` e o `useEffect` de tema são exercitados em `jsdom` 31.3.0 com `fetch` e
  `window.location` falsos, não em navegador real; a acessibilidade é estática/SSR, sem
  navegador/axe; o E2E de `tests/e2e/planejamento.mjs` prova fluxo, não percentual.
- **Custódia real do `wyd-admin`:** o E2E usa servidor HTTP falso; a prova contra o binário real não existe.
- **Carga de 10 mil anúncios:** o fechamento do mercado e suas métricas/alerta não foram medidos.
- **Paridade de monitoramento:** a implementação tem um resumo de fonte externa, não as seis telas do plano
  (`wyd-docs/docs/sistemas/wyd-portal/arquitetura/monitoramento.md` §11).

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página.
