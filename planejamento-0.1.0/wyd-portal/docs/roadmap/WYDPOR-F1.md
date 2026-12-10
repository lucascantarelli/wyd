# WYDPOR-F1 — Conta e personagens

> Pergunta: "o que a fatia F1 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-portal`
> Base: `docs/roadmap/roadmap.md` fatia F1; `docs/specs/requisitos.md` (`RF-POR-004`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-11-25
> DoD remedido em: 2026-12-11 (caixas fechadas com prova ou com escopo registrado)

**Estado:** aceito (2026-12-02)

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F1 — Conta e personagens
**Fase:** 2


## Contexto

A fatia F1 do `wyd-portal` cobre `/conta`, `/conta/personagens`, `/conta/seguranca`, `/conta/consentimentos`; criação de conta de jogo e existe para
cumprir `RF-POR-004` sem antecipar a fatia seguinte.

## Entregável

`/conta`, `/conta/personagens`, `/conta/seguranca`, `/conta/consentimentos`; criação de conta de jogo

## DoD

- [x] sexta conta recusada com mensagem de vaga. — `V`, 2026-12-11: `wyd-portal/tests/e2e/planejamento.mjs` F1 cria cinco contas (`201`) e a sexta recebe `409` com mensagem que casa `/vagas/i`.
- [x] personagem apagado não aparece. — `V`, 2026-12-11: o mesmo bloco marca `deleted_at` no personagem `Apagado…` e reprova se ele aparece na lista de `/api/conta/personagens`.
- [x] revogar sessão derruba a lista. — `V`, 2026-12-11: depois de `revogar-todas`, `GET /conta` responde `307` (para o login), então a sessão revogada não abre a lista.

## Fora de escopo

edição de personagem e inventário

## Depende de

F0; `0005`/`0006` aplicadas; view de `0029`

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
