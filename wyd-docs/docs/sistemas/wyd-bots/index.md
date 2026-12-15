# wyd-bots — visão geral

> Pergunta: "para que servem os bots e o que cada um prova?"
> Público: QA, arquitetura e operação
> Dono: equipe do wyd-bots

**Estado:** vigente (2026-12-15); `B0`, `B1`, `B2` e `B3` aplicadas.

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

A política do limiar de carga (`Q-BOT-3` = A) foi, mas a lacuna `LBOT-03`
continua **bloqueada como medição**, porque ainda não há número, conexão nem latência medidos. O ambiente alvo
(`LBOT-01`) fechou pela resposta do dono (`Q-BOT-1` = A): CI efêmero em runner hospedado,
com servidor descartável por execução. A conta e o personagem sintéticos (`LBOT-02`) fecharam na mesma
data (`Q-BOT-2` = A): seed declarativo em `crates/wyd-db/seeds/dev.sql`, aplicado no banco recriado por
execução. O artefato de falha (`LBOT-04`) fechou por regra vigente, porque a verificação já exigia
log + captura e `AGENTS.md` §5, item 7/`P-22` fixam a higiene. F1–F3 entregaram QA de processo, carga concorrente e convivência; em 2026-12-15 a `B0` aplicou
`environment` como `porta/ambiente` + `adaptador/ambiente/local` e publicou a matriz cenário → sistema →
expectativa, a `B1` ampliou contrato e sistema, a `B2` extraiu `modelo/` e `dominio/` puros (sem rede,
relógio ou ambiente) e a `B3` criou `porta/{ambiente,cliente_jogo,relogio,saida_relatorio}`,
`adaptador/cliente/http`, `aplicacao/{executar_cenario,executar_carga,executar_convivencia}` e
`bootstrap/{configuracao,processo}`, com `main.rs` fino e leitura de `WYD_BOTS_*` só no bootstrap:
são 37 testes verdes (19 lib, 7 contrato, 11 sistema), com relatórios fixos, limites de perfil, servidor falso
com status variados, falha isolada, dublês de cliente/relógio e despacho dos três cenários; cenários de processo não sorteiam.
O crate tem 27 `.rs` em `src/` (29 com os testes), 27 funções públicas e 2 alvos (`contrato`, `sistema`) e nenhum módulo acima de 300 linhas (maior `reporting/mod.rs`, 163); o job `bots / carga de processo` roda no CI. **Não há carga de fio**: ela depende
de `LPRT-03`/EPROD, e `LBOT-03` segue bloqueada como medição. Esta página não afirma conexões
simultâneas, latência nem taxa de sucesso do jogo.

## Limite desta documentação

- Não promete número de bots: limiar é medido, não estimado.
- Não autoriza bot em produção: o ambiente é CI efêmero (`Q-BOT-1` = A), e produção continua fora.
## Decisões registradas

As quatro perguntas do sistema foram respondidas ou derivadas: `Q-BOT-1` e `Q-BOT-2` = A, `Q-BOT-3` =
A (política de medição) e `Q-BOT-4` por regra vigente. `LBOT-01`, `LBOT-02` e `LBOT-04` fecharam;
`LBOT-03` **continua bloqueada como medição**, sem número inventado. O estado de cada lacuna está em
`lacunas.md`; a pauta em `../../checklist-aceite-donos.md` reúne a ordem das respostas.

## Mapa de páginas

Este mapa garante que toda página de `docs/` seja alcançável a partir deste índice; a pasta dona continua sendo a fonte do conteúdo.

### raiz

- [Módulos do `wyd-bots` — detalhamento](modulos.md)
- `Decisões do `wyd-bots` — ambiente, dado, limiar e artefato` (`planejamento-0.1.0/wyd-bots/docs/proposta-decisoes-bots.md`)

### arquitetura

- [componentes](arquitetura/componentes.md)
- [adr/index](arquitetura/adr/index.md)

### planos

- `reorganizacao-em-camadas` (`planejamento-0.1.0/wyd-bots/docs/planos/reorganizacao-em-camadas.md`)

### specs

- `requisitos` (`planejamento-0.1.0/wyd-bots/docs/specs/requisitos.md`)
