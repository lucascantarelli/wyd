# WYDDOC-F3 — Publicação e redirect

> Pergunta: "o que a fatia F3 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-docs`
> Base: `docs/roadmap/roadmap.md` fatia F3; `docs/specs/requisitos.md` (`RF-DOC-005`, `RF-DOC-006`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-12-02

**Estado:** aceito (2026-12-02)

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F3 — Publicação e redirect
**Fase:** 3


## Contexto

A fatia F3 do `wyd-docs` cobre workflow GitHub Pages, `redirects.tsv` e existe para
cumprir `RF-DOC-005`, `RF-DOC-006` sem antecipar a fatia seguinte.

## Entregável

workflow GitHub Pages, `redirects.tsv`

## DoD

- [x] publicação automática em `develop` — runs `46938990485` (2026-12-02, `7b26859`), `46920711777`
  (2026-12-02, `f990ba7`) e `46902616211` (2026-12-02, `b1c693d`) com `completed success`.
- [ ] rollback validado — **em aberto**: republicar um commit anterior pelo Pages não foi medido. O
  rollback de imagem foi exercitado (`make rollback TAG=<sha>`), mas não é o mesmo caminho.
- [x] redirect válido/inválido reprova duplicata — `RedirectTests` em
  `wyd-ops/tests/gate/checks/test_links.py` cobre 8 casos: redirect válido passa; origem duplicada,
  destino inexistente, origem sem página-stub, origem igual ao destino, stub apontando para outro lugar,
  stub sem `meta refresh` e destino que é outro stub reprovam. O mapa em uso só tem as três linhas de
  contrato, nenhum redirect ativo.

## Fora de escopo

geração de patch

## Depende de

F0–F2; `LPDOC-01`

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Prova parcial (2026-12-02)

`gh run list --workflow pages.yml` devolve três runs `completed success` disparados por push em
`develop`, o último em 2026-12-02. `cat wyd-docs/redirects.tsv` devolve só as três linhas de contrato,
e `pytest wyd-ops/tests/gate/checks/test_links.py` → 19 casos verdes, incluindo a classe
`RedirectTests`. O único item que falta é o rollback do Pages: enquanto ele não for medido, esta
fatia continua **não concluída** — o estado editorial desta página é `aceito` desde 2026-12-02, e o da
fatia, no `roadmap.md`, é `pendente` (issue #144). Os dois estados são coisas diferentes: `aceito` é da
página, `pendente` é da entrega.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F3 concluída em `docs/roadmap/roadmap.md`.
