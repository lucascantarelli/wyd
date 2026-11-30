> Pergunta: "quanto do planejamento do `wyd-portal` está escrito e o que existe do site hoje?"
> Público: produto/gestão, arquitetura, `wyd-portal` e quem acompanha o fechamento
> Dono: equipe do `wyd-portal`
> Base: `docs/planos/plano-de-testes.md`; `lacunas.md`; `wyd-portal/package.json`
> Revisado em: 2026-11-29

**Estado:** proposto (2026-11-29) — primeira escrita com número medido; o aceite é do dono.

# `wyd-portal` — métrica do planejamento

Esta página mede o **planejamento e o esqueleto do site**: páginas da árvore `docs/`, planos, roadmap e
o que existe em `wyd-portal/`. Não mede tráfego, audiência nem telas prontas.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e por pasta | telas e rotas implementadas |
| arquivos do esqueleto Next.js e do pacote versionado | cobertura de teste, `npm test` (não existe) |
| estado das lacunas do sistema | tráfego, audiência e uso |

## 2. Painel medido em 2026-11-29 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas autorais de `docs/` | **25** | `find wyd-docs/docs/sistemas/wyd-portal -name '*.md' -not -path '*/gerado/*' \| grep -v '/proposta-' \| wc -l` |
| páginas totais em `docs/` | **26** | `find wyd-docs/docs/sistemas/wyd-portal -name '*.md' \| wc -l` |
| páginas em `docs/planos/` | **2** | `find planejamento-1.0.0/wyd-portal/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **13** | `find planejamento-1.0.0/wyd-portal/docs/roadmap -name '*.md' \| wc -l` |
| arquivos em `wyd-portal/src/` | **10** | `find wyd-portal/src -type f \| wc -l` |
| arquivos versionados do portal | **18** | `git ls-files wyd-portal \| wc -l` |
| arquivos em `wyd-portal/tests/` | **4** (todos `.gitkeep`) | `find wyd-portal/tests -type f \| wc -l` |

O esqueleto é `src/app/layout.jsx` + `src/app/page.jsx` + `src/app/globals.css`; as pastas `admin`,
`auth`, `banco`, `bff`, `cache`, `monitoramento` e `observabilidade` têm só `.gitkeep` (`V`). O
`package.json` declara `dev`, `build` e `start`, e **não** declara `test` nem `test:coverage` (`V`).

## 3. O que a métrica não mede

- **Telas, BFF, autenticação e permissões:** planejados e sem arquivo de teste
  ([`plano-de-testes.md`](plano-de-testes.md)).
- **Cobertura:** não há `npm test`; a meta de 85% (`RNF-POR-006`) não é medida.
- **Decisões de escopo:** `M21` decidida; o que falta é implementação
  (`lacunas.md` — `planejamento-1.0.0/wyd-portal/lacunas.md`).

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página.
