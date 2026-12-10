# WYDPOR-F10 — Mercado: reputação e notificação

> Pergunta: "o que a fatia F10 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-portal`
> Base: `docs/roadmap/roadmap.md` fatia F10; `docs/specs/requisitos.md` (`RF-POR-029`, `RF-POR-030`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-11-25
> DoD remedido em: 2026-12-11 (caixas fechadas com prova ou com escopo registrado)

**Estado:** aceito (2026-12-02)

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F10 — Mercado: reputação e notificação
**Fase:** 6


## Contexto

A fatia F10 do `wyd-portal` cobre avaliação do comprador, agregado público do vendedor, central de avisos com contador e existe para
cumprir `RF-POR-029`, `RF-POR-030` sem antecipar a fatia seguinte.

## Entregável

avaliação do comprador, agregado público do vendedor, central de avisos com contador

## DoD

- [x] uma avaliação por transação e só pelo comprador. — `V`, 2026-12-11: `wyd-portal/tests/e2e/planejamento.mjs` F10 recebe `201` do comprador e `409` na repetição; o vendedor tentando avaliar recebe `403`.
- [x] agregado confere com as transações concluídas. — `V`, 2026-12-11: com a avaliação visível, `portal.market_reputation.rating_count` vale 1.
- [x] avaliação oculta não soma. — `V`, 2026-12-11: depois de ocultar, o mesmo contador volta a 0.
- [x] cada evento gera um aviso por destinatário. — `V`, 2026-12-11: o bloco exige aviso não lido na conta do comprador e na do vendedor, cada uma com a própria lista.
- [x] contador zera ao ler. — `V`, 2026-12-11: depois de `POST /api/mercado/notificacoes`, o `unread` do comprador é 0.

## Fora de escopo

comentário com resposta do vendedor e moderação editorial de texto livre

## Depende de

F8 e F9 (transação concluída é a base da avaliação)

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F10 concluída em `docs/roadmap/roadmap.md`.
