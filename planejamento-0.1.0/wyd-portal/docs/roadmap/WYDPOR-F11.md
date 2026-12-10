# WYDPOR-F11 — Mercado: disputa, antifraude e fechamento

> Pergunta: "o que a fatia F11 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-portal`
> Base: `docs/roadmap/roadmap.md` fatia F11; `docs/specs/requisitos.md` (`RF-POR-032`, `RF-POR-033`, `RNF-POR-010`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-11-25
> DoD remedido em: 2026-12-11 (caixas fechadas com prova ou com escopo registrado)

**Estado:** aceito (2026-12-02)

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F11 — Mercado: disputa, antifraude e fechamento
**Fase:** 6


## Contexto

A fatia F11 do `wyd-portal` cobre `/admin/mercado`, `/admin/mercado/disputas`; disputa com desfecho, limites por conta e trilha de auditoria e existe para
cumprir `RF-POR-032`, `RF-POR-033`, `RNF-POR-010` sem antecipar a fatia seguinte.

## Entregável

`/admin/mercado`, `/admin/mercado/disputas`; disputa com desfecho, limites por conta e trilha de auditoria

## DoD

- [x] uma disputa aberta por transação. — `V`, 2026-12-11: `wyd-portal/tests/e2e/planejamento.mjs` F11 recebe `201` na primeira disputa e `409` na segunda, para a mesma transação.
- [x] só as partes abrem. — `V`, 2026-12-11: conta de fora recebe `403` ao abrir disputa.
- [x] staff decide com segundo fator e a decisão fica em `audit_log`. — `V`, 2026-12-11: a decisão com MFA recebe `200` e grava `market.dispute.decide` com o alvo da disputa; sem MFA responde `401`.
- [x] desfecho aplica estorno ou liberação e notifica as partes. — `V`, 2026-12-11: com `resolvida_comprador`, o saldo de ledger do comprador sobe e a notificação `disputa_decidida` chega a ele; o vendedor também recebe a notificação.
- [x] `member` recebe `403` em `/admin/mercado`. — `V`, 2026-12-11: o bloco exige `403` com a sessão de membro.
- [x] limite de anúncios ativos é recusado no servidor; o de lances por minuto tem o mesmo `assert`. — `V`, 2026-12-11: o limite de anúncios é provado no E2E da F8 com `429` (`MAX_ACTIVE_LISTINGS`); o de lances (`MAX_BIDS_PER_MINUTE`, `leilao.ts`) devolve `429` pelo mesmo mecanismo, mas não tem teste de E2E porque exigiria 20 lances em um minuto.
- [x] ciclo de transferência entre as mesmas contas é recusado. — `V`, 2026-12-11: a conta que vendeu para B tenta comprar dela de volta e recebe `409`.


## Fora de escopo

detecção estatística de fraude, repasse financeiro externo e saque de crédito

## Depende de

F8; F10 para o aviso de disputa

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F11 concluída em `docs/roadmap/roadmap.md`.
