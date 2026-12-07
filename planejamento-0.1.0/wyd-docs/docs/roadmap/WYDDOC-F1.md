# WYDDOC-F1 — Gate de link, âncora, nav, título

> Pergunta: "o que a fatia F1 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-docs`
> Base: `docs/roadmap/roadmap.md` fatia F1; `docs/specs/requisitos.md` (`RF-DOC-002`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-12-02

**Estado:** aceito (2026-12-02)
**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F1 — Gate de link, âncora, nav, título
**Fase:** 2


## Contexto

A fatia F1 do `wyd-docs` cobre o domínio `links` do CLI e existe para
cumprir `RF-DOC-002` sem antecipar a fatia seguinte.

## Entregável

`wyd-ops/src/wyd_ops/gate/checks/links.py`, com teste em
`wyd-ops/tests/gate/checks/test_links.py`. O `verificar.py site` do `wyd-docs` não existe mais: a
checagem vive no CLI desde a migração de 2026-11-30.

## DoD

- [x] link quebrado, âncora inexistente, nav/título ausentes reprova — provado por 19 casos em
  `wyd-ops/tests/gate/checks/test_links.py` (link quebrado, âncora inexistente, página sem navegação
  lateral, página sem título e o contrato de stub/redirect); o check varre 267 páginas e 280 fontes.

## Fora de escopo

contagens

## Depende de

F0

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `escrever-infra` |
| `skills_complementares` | `writing-plans` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Prova do aceite (2026-12-02)

`uv run --project wyd-ops --frozen wyd-ops gate check links --root .` → `✅ gate: PASS (check, 8.3s)`,
`links PASS 8.3s 267 páginas, 280 fontes`; `pytest wyd-ops/tests/gate/checks/test_links.py` → 19 casos
verdes, contados por `grep -c '^def test_'` no arquivo. `make gate-fast` verde na mesma árvore. O
`make prova-testes` **não** cobre o domínio `links`: ele perturba as citações de `CITACOES` do domínio
`testes` para provar aquele check.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F1 concluída em `docs/roadmap/roadmap.md`.
