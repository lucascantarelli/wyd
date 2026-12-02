# WYDLCH-F2 — Serverlist e itemlist

> Pergunta: "o que a fatia F2 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-launcher`
> Base: `docs/roadmap/roadmap.md` fatia F2; `docs/specs/requisitos.md` (`RF-LCH-005`, `RF-LCH-006`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-11-25

**Estado:** aceito (2026-12-02)

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F2 — Serverlist e itemlist
**Fase:** 2


## Contexto

A fatia F2 do `wyd-launcher` cobre leitura de serverlist/itemlist, conexão ao canal e existe para
cumprir `RF-LCH-005`, `RF-LCH-006` sem antecipar a fatia seguinte.

## Entregável

leitura de serverlist/itemlist, conexão ao canal

## DoD

- [ ] lista vazia mostra estado vazio.
- [ ] canal inválido é recusado.

## Fora de escopo

telemetria

## Depende de

F1

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F2 concluída em `docs/roadmap/roadmap.md`.
