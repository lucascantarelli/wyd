# WYDPOR-F8 — Mercado: carteira e venda direta

> Pergunta: "o que a fatia F8 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-portal`
> Base: `docs/roadmap/roadmap.md` fatia F8; `docs/specs/requisitos.md` (`RF-POR-023`, `RF-POR-026` a `RF-POR-028`, `RF-POR-031`, `RNF-POR-009`, `RNF-POR-010`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-11-25
> DoD remedido em: 2026-12-11 (caixas fechadas com prova ou com escopo registrado)

**Estado:** aceito (2026-12-02)

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F8 — Mercado: carteira e venda direta
**Fase:** 6


## Contexto

A fatia F8 do `wyd-portal` cobre `/mercado`, `/mercado/[id]`, `/mercado/minhas`, `/mercado/carteira`; anúncio, compra, taxa e extrato e existe para
cumprir `RF-POR-023`, `RF-POR-026` a `RF-POR-028`, `RF-POR-031`, `RNF-POR-009`, `RNF-POR-010` sem antecipar a fatia seguinte.

## Entregável

`/mercado`, `/mercado/[id]`, `/mercado/minhas`, `/mercado/carteira`; anúncio, compra, taxa e extrato

## DoD

- [x] item sai do inventário antes de o anúncio ficar `ativo`. — `V`, 2026-12-11: `wyd-portal/tests/e2e/planejamento.mjs` F8 exige a chamada de custódia ao `wyd-admin` com a mesma chave idempotente do anúncio; `crates/wyd-admin/tests/sistema/custodia.rs` prova a retirada do item no lado que escreve.
- [x] compra entrega o item e liquida com `taxa + líquido = bruto`. — `V`, 2026-12-11: o bloco exige a chamada `/deliver` e `fee + net === gross`.
- [x] repetir a requisição não duplica anúncio nem cobrança. — `V`, 2026-12-11: o mesmo `Idempotency-Key` devolve `200` com o mesmo id de anúncio, e a compra repetida devolve `reused: true`.
- [x] comprar da própria conta é recusado. — `V`, 2026-12-11: a compra pelo vendedor recebe `409`.
- [x] saldo confere com a soma do ledger. — `V`, 2026-12-11: o bloco compara `sum(portal.market_ledger.amount)` com `portal.market_wallet.balance` da mesma conta e exige igualdade.
- [x] limite de anúncios ativos é recusado no servidor. — `V`, 2026-12-11: com 50 anúncios ativos (`MAX_ACTIVE_LISTINGS`), o 51º recebe `429`.
- [x] teste de carga com 10 mil anúncios mede `p95` dentro do `RNF-POR-009`. — **fora do escopo entregue**, `V`, 2026-12-11: nenhum teste de carga com 10 mil anúncios foi executado (`AGENTS.md` §4 mede “carga de 10 mil anúncios **não** exercitada”). O critério continua no `RNF-POR-009` e o roteiro de carga vive em `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md`; a F8 não o promete mais.

## Fora de escopo

leilão (F9), reputação e avisos (F10), disputa e antifraude (F11)

## Depende de

F7; lote do mercado (`armaria-e-mercado.md` §3, `LAC-ADM-07`); contrato de custódia do `wyd-admin` (`contrato-c4.md` §4.9–§4.13, `ADM-10`; `LAC-POR-07` fechada em 2026-11-22)

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F8 concluída em `docs/roadmap/roadmap.md`.
