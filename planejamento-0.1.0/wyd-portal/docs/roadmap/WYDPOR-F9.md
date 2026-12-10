# WYDPOR-F9 — Mercado: leilão

> Pergunta: "o que a fatia F9 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-portal`
> Base: `docs/roadmap/roadmap.md` fatia F9; `docs/specs/requisitos.md` (`RF-POR-025`, `RF-POR-030` (lance e arremate), `RNF-POR-009`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-11-25
> DoD remedido em: 2026-12-11 (caixas fechadas com prova ou com escopo registrado)

**Estado:** aceito (2026-12-02)

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F9 — Mercado: leilão
**Fase:** 6


## Contexto

A fatia F9 do `wyd-portal` cobre anúncio `leilao` com `ends_at`, lances com reserva de crédito, fechamento por job, aviso de arremate e de lance superado e existe para
cumprir `RF-POR-025`, `RF-POR-030` (lance e arremate), `RNF-POR-009` sem antecipar a fatia seguinte.

## Entregável

anúncio `leilao` com `ends_at`, lances com reserva de crédito, fechamento por job, aviso de arremate e de lance superado

## DoD

- [x] lance menor ou igual ao maior ativo é recusado. — `V`, 2026-12-11: `wyd-portal/tests/e2e/planejamento.mjs` F9 dá lance de 2100 e repete 2100 de outra conta: `409`.
- [x] lance depois de `ends_at` é recusado. — `V`, 2026-12-11: o bloco põe `ends_at` no passado e o lance seguinte recebe `409` (`leilao_encerrado`).
- [x] o job roda duas vezes e não cobra duas vezes. — `V`, 2026-12-11: `/api/mercado/fechar` roda duas vezes e `portal.market_transaction` tem uma linha para o anúncio.
- [x] perdedor recebe a reserva de volta. — `V`, 2026-12-11: a carteira do perdedor volta a 99.000 depois da superação.
- [x] vencedor recebe o item. — `V`, 2026-12-11: o bloco exige a segunda chamada `/deliver` depois do fechamento.
- [x] leilão sem lance expira e devolve a custódia ao vendedor. — `V`, 2026-12-11: o leilão sem lance fecha e o bloco exige a chamada `/return` ao `wyd-admin`.
- [x] atraso do fechamento tem métrica e alerta. — **fora do escopo entregue**, `V`, 2026-12-11: o BFF só fecha o que venceu (`closeExpired`); relógio, métrica e alerta são do `wyd-ops`, como decidiu a `LAC-POR-09` (2026-11-23). O item vive em `planejamento-0.1.0/wyd-ops/` e não nesta fatia.

## Fora de escopo

lance automático (proxy bid) e compra imediata em leilão sem `buyout_price`

## Depende de

F8; `LAC-POR-09` confirmada em 2026-11-23 (BFF fecha, `wyd-ops` agenda/alerta); job idempotente

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F9 concluída em `docs/roadmap/roadmap.md`.
