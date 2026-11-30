> Pergunta: "quanto do planejamento do `wyd-ops` está escrito e qual é o estado medido da automação?"
> Público: produto/gestão, arquitetura, `wyd-ops` e quem acompanha o fechamento
> Dono: equipe do `wyd-ops`
> Base: `docs/planos/plano-de-testes.md`; `docs/planos/pipeline-ci-cd.md`; `lacunas.md`
> Revisado em: 2026-11-29

**Estado:** proposto (2026-11-29) — primeira escrita com número medido; o aceite é do dono.

# `wyd-ops` — métrica do planejamento

Esta página mede o **planejamento e a automação** do `wyd-ops`: páginas da árvore `docs/`, planos,
roadmap e o que existe em `scripts/`, `.github/` e testes. Não mede produção, custo nem latência.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e por pasta | volume de execução de CI, minutos consumidos |
| scripts, actions, workflows e testes existentes | cobertura de linha dos scripts |
| estado das lacunas do sistema | RPO/RTO, provedor e backup (`OPS-04`) |

## 2. Painel medido em 2026-11-29 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas autorais de `docs/` | **48** | `find wyd-docs/docs/sistemas/wyd-ops -name '*.md' -not -path '*/gerado/*' \| grep -v '/proposta-' \| wc -l` |
| páginas totais em `docs/` | **49** | `find wyd-docs/docs/sistemas/wyd-ops -name '*.md' \| wc -l` |
| páginas em `docs/planos/` | **9** | `find planejamento-1.0.0/wyd-ops/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **8** | `find planejamento-1.0.0/wyd-ops/docs/roadmap -name '*.md' \| wc -l` |
| scripts `.mjs` em `scripts/` | **8** | `find wyd-ops/scripts -name '*.mjs' \| wc -l` |
| testes Node | **2** | `find wyd-ops/tests/unitario -name '*.mjs' \| wc -l` |
| actions compostas | **7** | `find .github/actions -mindepth 1 -maxdepth 1 -type d \| wc -l` |
| workflows | **6** | `ls .github/workflows/*.yml \| wc -l` |

Os testes Node são `sync-issue-status.test.mjs` e `notificacao.test.mjs`; o job `scripts` de
`.github/workflows/ci.yml` os executa (`V`).

## 3. O que a métrica não mede

- **Hospedagem de produção:** provedor, VPS, backup e RPO/RTO dependem de `OPS-04`
  (`lacunas.md` — `planejamento-1.0.0/wyd-ops/docs/lacunas.md`).
- **Cobertura e duração de CI:** não há piso de cobertura para os scripts nem histórico de minutos.
- **Gate por sistema:** o gate de capacidade por sistema ainda não existe; o gate de documentação é
  de `wyd-docs`.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial são de `wyd-docs/wyd-docs-1.0.0.md` §9.1 e não são
repetidos aqui.
