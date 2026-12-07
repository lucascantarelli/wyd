# WYDSRV-F1 — Composição e canal

> Pergunta: "o que a fatia F1 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-server`
> Base: `docs/roadmap/roadmap.md` fatia F1; `docs/specs/requisitos.md` (`RF-SRV-003`, `RF-SRV-004`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-12-02

**Estado:** aceito (2026-12-02)

**Concluída:** 2026-12-04, com a prova do DoD registrada no PR do lote.

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F1 — Composição e canal
**Fase:** 2


## Contexto

A fatia F1 do `wyd-server` cobre um processo por canal, bootstrap, graceful shutdown e existe para
cumprir `RF-SRV-003`, `RF-SRV-004` sem antecipar a fatia seguinte.

**Boot até a primeira conexão aceita:** é medido **aqui**, quando o F1 existir (`RNF-SRV-002`, socket +
banco alcançável + tick). O `wyd-db` mede só até a primeira conexão **do pool** (`CAP-39`, medido em
2026-12-02); listener e prontidão não são do banco.

## Entregável

um processo por canal, bootstrap, graceful shutdown

## DoD

- [ ] processo sobe/desce sem leak.
- [ ] shutdown drena fila pendente.
- [ ] teste de restart verde.

## Fora de escopo

controle HTTP

## Depende de

F0; captura S7

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F1 concluída em `docs/roadmap/roadmap.md`.
