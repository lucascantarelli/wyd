# wyd-bots — visão geral

> Pergunta: "para que servem os bots e o que cada um prova?"
> Público: QA, arquitetura e operação
> Dono: equipe do wyd-bots
> Base: `wyd-protocol-0.1.0.md` §1.4; `AGENTS.md` §8
> Revisado em: 2026-12-04

**Estado:** proposto (2026-11-22); **F1–F3 implementadas** em 2026-12-04 (`V`, PR #335)

O `wyd-bots` usa o mesmo codec do servidor em modo cliente para três papéis: **QA de fio** (fluxo
ponta a ponta), **carga** (N conexões com perfil declarado) e **convivência** (presença sintética
controlada). É o nível mais alto e mais caro da pirâmide; não substitui teste unitário nem de
contrato.

## O que ele não faz

| Fora | Dono |
|---|---|
| codec e layout do fio | `wyd-protocol` |
| socket, sessão, rate-limit | `wyd-net` |
| regra de jogo | `wyd-core` / `wyd-sim` |
| ambiente e infraestrutura | `wyd-ops` |
| métrica de produção | `wyd-ops` |

## O que falta

A política do limiar de carga (`Q-BOT-3` = A) foi decidida em 2026-11-23, mas a lacuna `LBOT-03`
continua **bloqueada como medição**, porque ainda não há número, conexão nem latência medidos. O ambiente alvo
(`LBOT-01`) fechou em 2026-11-23 pela resposta do dono (`Q-BOT-1` = A): CI efêmero em runner hospedado,
com servidor descartável por execução. A conta e o personagem sintéticos (`LBOT-02`) fecharam na mesma
data (`Q-BOT-2` = A): seed declarativo em `crates/wyd-db/seeds/dev.sql`, aplicado no banco recriado por
execução. O artefato de falha (`LBOT-04`) fechou na mesma data por regra vigente, porque o gate já exigia
log + captura e `AGENTS.md` §5, item 7/`P-22` fixam a higiene. F1–F3 entregaram QA de processo, carga
concorrente e convivência em 9 `.rs`, com 2 alvos (`contrato`, `sistema`) e 20 blocos `#[test]`; o job
`bots / carga de processo` roda no CI. **Não há carga de fio**: ela depende de `LPRT-03`/EPROD, e
`LBOT-03` segue bloqueada como medição. Esta página não afirma conexões simultâneas, latência nem taxa
de sucesso do jogo.

## Limite desta documentação

- Não promete número de bots: limiar é medido, não estimado.
- Não autoriza bot em produção: o ambiente é CI efêmero (`Q-BOT-1` = A), e produção continua fora.
## Decisões registradas

As quatro perguntas do sistema foram respondidas ou derivadas: `Q-BOT-1` e `Q-BOT-2` = A, `Q-BOT-3` =
A (política de medição) e `Q-BOT-4` por regra vigente. `LBOT-01`, `LBOT-02` e `LBOT-04` fecharam;
`LBOT-03` **continua bloqueada como medição**, sem número inventado. O estado de cada lacuna está em
`lacunas.md`; a pauta em `../../wyd-ops/docs/pauta-de-decisoes-pendentes.md` reúne a ordem das respostas.

## Mapa de páginas

Este mapa garante que toda página de `docs/` seja alcançável a partir deste índice; a pasta dona continua sendo a fonte do conteúdo.

### raiz

- [Módulos do `wyd-bots` — detalhamento](modulos.md)
- `Decisões do `wyd-bots` — ambiente, dado, limiar e artefato` (`planejamento-0.1.0/wyd-bots/docs/proposta-decisoes-bots.md`)

### arquitetura

- [componentes](arquitetura/componentes.md)
- [adr/index](arquitetura/adr/index.md)

### planos

- `plano-de-testes` (`planejamento-0.1.0/wyd-bots/docs/planos/plano-de-testes.md`)

### roadmap

- `index` (`planejamento-0.1.0/wyd-bots/docs/roadmap/index.md`)
- `roadmap` (`planejamento-0.1.0/wyd-bots/docs/roadmap/roadmap.md`)

### specs

- `requisitos` (`planejamento-0.1.0/wyd-bots/docs/specs/requisitos.md`)
