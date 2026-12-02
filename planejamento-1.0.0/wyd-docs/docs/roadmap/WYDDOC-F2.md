# WYDDOC-F2 — Contagens e censos

> Pergunta: "o que a fatia F2 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-docs`
> Base: `docs/roadmap/roadmap.md` fatia F2; `docs/specs/requisitos.md` (`RF-DOC-003`, `RF-DOC-004`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-12-02

**Estado:** aceito (2026-12-02)
**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F2 — Contagens e censos
**Fase:** 2


## Contexto

A fatia F2 do `wyd-docs` cobre os domínios `contagens` e `censos` do CLI e existe para
cumprir `RF-DOC-003`, `RF-DOC-004` sem antecipar a fatia seguinte.

## Entregável

`wyd-ops/src/wyd_ops/gate/checks/contagens.py` e `wyd-ops/src/wyd_ops/gate/checks/censos.py`, com teste
em `wyd-ops/tests/gate/checks/test_contagens.py` e `test_censos.py`. Os `verificar-contagens.py` e
`verificar-censos.py` do `wyd-docs` não existem mais: o conteúdo foi para o CLI na migração de
2026-11-30.

## DoD

- [x] soma/citação divergente reprova — provado por 4 casos em `test_contagens.py`
  (citação de censo com unidade antiga, contagem de `RF` divergente, entre outros) e 12 casos em
  `test_censos.py` (ato sem aceite, citação velha abaixo da metade do total, entre outros).
- [x] gate verde — `gate check contagens` e `gate check censos` PASS na árvore aceita.

## Fora de escopo

publicação

## Depende de

F0

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Prova do aceite (2026-12-02)

`uv run --project wyd-ops --frozen wyd-ops gate check contagens --root .` → `contagens PASS 1.7s` com
35 arquivos, 109 `Tab.`, 109 DDL, 35 plano e 280 páginas montadas; o censo medido é 521 páginas de
documentação = 275 publicadas + 246 de planejamento, com **115** `aceito` · **405** `proposto` · 0 sem
linha · 1 fora do censo. `pytest wyd-ops/tests/gate/checks/test_contagens.py
wyd-ops/tests/gate/checks/test_censos.py` → 16 casos verdes (4 + 12, contados por
`grep -c '^def test_'`). O censo de 115/405 é o medido depois do aceite desta fatia e de F1; o dono do
total é `wyd-docs-1.0.0.md` §9.1.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F2 concluída em `docs/roadmap/roadmap.md`.
