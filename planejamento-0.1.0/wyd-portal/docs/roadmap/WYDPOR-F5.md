# WYDPOR-F5 — Admin: jogadores, contas e economia

> Pergunta: "o que a fatia F5 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-portal`
> Base: `docs/roadmap/roadmap.md` fatia F5; `docs/specs/requisitos.md` (`RF-POR-011`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-11-25
> DoD remedido em: 2026-12-11 (caixas fechadas com prova ou com escopo registrado)

**Estado:** aceito (2026-12-02)

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F5 — Admin: jogadores, contas e economia
**Fase:** 4


## Contexto

A fatia F5 do `wyd-portal` cobre `/admin/jogadores*`, `/admin/contas*`, `/admin/economia*`, `/admin/seguranca` e existe para
cumprir `RF-POR-011` sem antecipar a fatia seguinte.

## Entregável

`/admin/jogadores*`, `/admin/contas*`, `/admin/economia*`, `/admin/seguranca`

## DoD

- [x] ficha não devolve hash. — `V`, 2026-12-11: `wyd-portal/tests/e2e/planejamento.mjs` F5 exige `200` em `/admin/contas/{id}` e reprova o prefixo `$argon2` no HTML.
- [x] bloqueio sem motivo recusado. — `V`, 2026-12-11: o bloco envia moderação sem motivo e recebe `400`.
- [x] ajuste de moeda vira linha no ledger. — `V`, 2026-12-11: o E2E exige a chamada `/accounts/{id}/wallet-adjustments` do portal ao `wyd-admin`, e `crates/wyd-admin/tests/sistema/integracao_pg.rs` (`carteira_grava_saldo_ledger_e_auditoria`) prova saldo, linha de ledger e auditoria no lado que escreve.
- [x] toda ação com autor em `audit_log`. — `V`, 2026-12-11: o E2E prova a auditoria da alteração de canal com autor; o mesmo teste de `wyd-admin` cobre o ajuste de carteira. O portal passa `session.personId` como autor em `adminPost`.

## Fora de escopo

alteração de inventário item a item (precisa de decisão de operação)

## Depende de

F4; `0005`, `0006`, `0008`–`0011`; `wyd-admin` para ação no processo

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `frontend-design` |
| `skills_complementares` | `escrever-documentacao` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F5 concluída em `docs/roadmap/roadmap.md`.
