# wyd-bots — visão geral

> Pergunta: "para que servem os bots e o que cada um prova?"
> Público: QA, arquitetura e operação
> Dono: equipe do wyd-bots

**Estado:** vigente (2026-12-18); `B0`–`B6` aplicadas (a `B5` no contrato CPSock disponível; a `B6` fechou guardas e documentação; revisão de 2026-12-17 ampliou os testes de protocolo do cliente CPSock; revisão de 2026-12-18 endureceu o cliente HTTP com prazos configuráveis, teto de corpo em streaming e erro tipificado, e o cliente CPSock com prazo total único).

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

A política do limiar de carga (`Q-BOT-3` = A) fechou e `LBOT-03` fechou no **escopo de processo**
(execução datada local e job `bots-carga` com piso P95 <= 500 ms); a escada de jogo e as recusas por
motivo seguem bloqueadas por `LPRT-03`/captura. O ambiente alvo
(`LBOT-01`) fechou pela resposta do dono (`Q-BOT-1` = A): CI efêmero em runner hospedado,
com servidor descartável por execução. A conta e o personagem sintéticos (`LBOT-02`) fecharam na mesma
data (`Q-BOT-2` = A): seed declarativo em `crates/wyd-db/seeds/dev.sql`, aplicado no banco recriado por
execução. O artefato de falha (`LBOT-04`) fechou por regra vigente, porque a verificação já exigia
log + captura e `AGENTS.md` §5, item 7/`P-22` fixam a higiene. F1–F3 entregaram QA de processo, carga concorrente e convivência; em 2026-12-15 a `B0` aplicou
`environment` como `porta/ambiente` + `adaptador/ambiente/local` e publicou a matriz cenário → sistema →
expectativa, a `B1` ampliou contrato e sistema, a `B2` extraiu `modelo/` e `dominio/` puros (sem rede,
relógio ou ambiente) e a `B3` criou `porta/{ambiente,cliente_jogo,relogio,saida_relatorio}`,
`adaptador/cliente/http`, `aplicacao/{executar_cenario,executar_carga,executar_convivencia}` e
`bootstrap/{configuracao,processo}`, com `main.rs` fino e leitura de `WYD_BOTS_*` só no bootstrap.
Em 2026-12-16 a `B4` trouxe o cliente CPSock de login (`porta/cliente_cpsock` +
`adaptador/cliente/cpsock`, usando `wyd-protocol`), provado contra o adaptador real do `wyd-server` em
loopback (`tests/cpsock.rs`, aceite e recusa, sem `sleep`), e separou o formato texto/JSON e o hash em
`adaptador/relatorio/{texto,json}`. No mesmo dia a `B5` cobriu o contrato CPSock disponível: login e
movimento (seleção de personagem + passo `Action`) em `modelo/cenario`, `aplicacao/{executar_login,
executar_movimento}`, `porta/cliente_cpsock`, `adaptador/cliente/cpsock` e CLI `login`/`movimento` em
`bootstrap/jogo`; `tests/jogo.rs` prova feliz, recusa e isolamento contra `atender` real do `wyd-server`
em loopback, sem `sleep`, o caminho feliz da CLI `login`/`movimento` e recusa de argumento inválido/credencial ausente da CLI sem expor senha. A `B6` fechou a guarda em `tests/qualidade/guardas.rs` (4 testes): importação
entre camadas (inclui `lib.rs`/`main.rs`), dependências/termos por camada (inclui `sqlx`) e teto de
300 linhas que reprova pelo nome em prova sintética 300/301 (`dominio/grande.rs (301 linhas)`). O plano `B0`–`B6` está concluído e não há próximo
item desbloqueado no `wyd-bots`. Combate, skill, item, trade, quest, morte e canal ficam `H` em
`LBOT-05`. São 79 testes verdes (33 lib, 11 contrato, 12 cpsock, 5 jogo, 18 sistema), com relatórios fixos,
limites de perfil, servidor falso com status variados, falha isolada, dublês de cliente/relógio, despacho
dos cenários, guardas de importação/teto, erros de protocolo no cliente CPSock (checksum, `Size`,
`CNFAccountLogin`, opcode, `AlreadyPlaying`, seleção recusada, corpo inválido, `ClientTick` divergente,
login recusado no movimento, opcodes inesperados e corpos inválidos de recusa/`CreateMob`/`Action`),
prazo total do CPSock (conta-gotas e atraso entre fases) e prazos/limites do cliente HTTP (corpo no
limite e acima, resposta atrasada, envio lento, resposta truncada, `ErroHttp` tipificado e mapeamento
no relatório de QA). O crate tem 37 `.rs` em `src/` (2719 linhas; 43 com os testes, incluindo a fixture
`tests/jogo/suporte.rs`; 6 `.rs` de teste com 2120 linhas), 41 funções públicas e 4 alvos
(`contrato`, `cpsock`, `jogo`, `sistema`) e nenhum módulo acima de 300 linhas (maior
`adaptador/cliente/cpsock.rs`, 281); o job `bots / carga de processo` roda no CI, que permanece intacto
nesta fila. **Não há carga de fio** e `LBOT-03` segue bloqueada como medição de jogo. Esta página não
afirma conexões simultâneas, latência nem taxa de sucesso do jogo. Em 2026-12-18 os clientes HTTP de saída do `wyd-portal` (gateway, sessões, admin e
métricas) também foram endurecidos; o cliente TCP de controle de `wyd-client/tools` (`responder`)
também foi endurecido em 2026-12-18 (`src/controle.rs`), com prazos de conexão, escrita, leitura e
total, teto de resposta e `ErroControle` tipificado; o cliente CPSock ganhou prazo total único em
`adaptador/cliente/cpsock/prazo.rs` na mesma data, sem próximo candidato registrado da revisão
completa.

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
