> Pergunta: "qual é a fila de execução do WYD 0.1.0, coerente com os planos aceitos e com o estado medido?"
> Público: dono do produto, arquitetura, equipes de sistema e agentes
> Dono: arquitetura + wyd-ops (execução e CI)
> Base: `checklist-aceite-donos.md`; `revisao-do-planejamento-2026-12-15.md`; `GAP_INVENTORY.md`; planos de camadas aceitos em 2026-12-15
> Revisado em: 2026-12-15

**Estado:** fila ativa (2026-12-15). A ordem combina o caminho crítico de captura com a fase `0` de cada plano de camadas; o que depende de cliente real ou operador fica marcado como bloqueado, não como feito.

## 1. Ordem imediata

| # | Item | Sistema(s) | Estado | Pronto quando |
|---:|---|---|---|---|
| 1 | Restaurar a CLI `wyd-captura` em `wyd-client/tools/` e reintegrar ao workspace | `wyd-client` | **feito (2026-12-15):** 33 testes, `fmt` e `clippy` verdes; membro de `members`/`default-members` | CLI compila e testa no workspace |
| 2 | `R0` do `wyd-server`: remover `config`/`auth`, medir módulos, mapear rotas/flags e variáveis | `wyd-server` | **feito (2026-12-15):** reservas removidas, 90 testes verdes; matriz rota → handler → teste e mapa de `.env` em `componentes.md`; achados: `/ready` fixo em `true` e flag `control` não consultada | matriz registrada; nenhum módulo de uma linha sem decisão |
| 3 | Captura A1 com o cliente 7662 no ECAP + segunda leitura | `wyd-client`, `wyd-server`, `wyd-protocol` | **bloqueado:** falta operador com `WYD.exe` real; `LCLI-03`, `LPRT-03`/`LPRT-06` abertas | ficha datada, segunda leitura e golden `G-LOGIN` |
| 4 | `R1` do `wyd-server`: cobrir login aceito/recusado, controle, entrega, health/ready e desligamento; login real nos dois canais | `wyd-server` | pendente | `cargo test -p wyd-server` verde com os dois canais |
| 5 | `P0` do `wyd-protocol`: inventário opcode → payload → fixture → estado sem inventar handshake | `wyd-protocol` | pendente | matriz completa com captura ou `H` declarado |
| 6 | `N0`/`N1` do `wyd-net`: remover `reconnect`/`routing`, medir limites e testar sessão/fila/timeout | `wyd-net` | pendente | testes verdes sem `sleep` arbitrário |
| 7 | `C0` do `wyd-core` e `S0`/`S1` do `wyd-sim`: matriz regra → módulo → teste → fonte e vetores de contrato | `wyd-core`, `wyd-sim` | pendente | regras/fórmulas com fonte ou `H` e testes de borda |
| 8 | `L0`/`U0` do launcher e UI: matriz campo/comando → arquivo → teste | `wyd-launcher`, `wyd-launcher-ui` | pendente | matriz publicada; `U1` só no Windows |

## 2. Fases `0` por sistema (planos aceitos)

| Sistema | Fase `0` | Observação |
|---|---|---|
| `wyd-server` | `R0` verdade (feito) | reservas removidas, matriz e ambiente registrados; achados de prontidão e flag `control` seguem para `R1`/`R5` |
| `wyd-protocol` | `P0` inventário | não fecha handshake sem captura |
| `wyd-net` | `N0` verdade | remover `reconnect`/`routing`; matriz de limite por conexão |
| `wyd-core` | `C0` verdade | matriz regra → módulo → teste → fonte |
| `wyd-sim` | `S0` verdade/contrato | catálogo de fórmulas e entradas/saídas |
| `wyd-bots` | `B0` verdade | `environment` como porta; matriz cenário → sistema → expectativa |
| `wyd-launcher` | `L0` verdade | matriz campo → arquivo → teste → fixture |
| `wyd-launcher-ui` | `U0` verdade | matriz comando → núcleo → estado → teste |
| `wyd-admin` | `P0` verdade e limpeza | remover módulos mortos; alinhar portal/dublê/docs; documentar `0039` |
| `wyd-portal` | `P0` verdade e limpeza | remover `cache`/`monitoramento`/`observabilidade` vazios; alinhar docs; `P7` já feito |
| `wyd-db` | `B0`/`W0` aceite e páginas | `B1` já medido; `B2`–`B4` dependem da resposta do dono; `0039` pendente |
| `wyd-ops` | sem plano de camadas | manter CI intacto e não criar scripts sem autorização |

## 3. Fora da fila imediata e bloqueios

- `LNET-01` (medição de carga em loopback), `LSIM-09` (fonte do deslocamento) e `A11`/`A20`/`M21` (evidência externa ou decisão do dono) seguem em `GAP_INVENTORY.md`.
- Worktree: a árvore está suja; criar worktree agora não herda alterações não commitadas nem `target/`, e não há ganho de escrita paralela. Só usar depois de commit/stash.
- Não há commit, push, mudança de CI nem execução do gate nesta fila.
