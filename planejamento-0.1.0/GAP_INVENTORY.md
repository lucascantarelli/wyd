# Gap Inventory — estado e pendências

Data: 2026-12-15. Fonte de medição e estado corrente do planejamento.

## Estado medido

| Fato | Estado atual |
|---|---|
| Série de migrations | 38 arquivos `.sql`, `0001`–`0038`, em `crates/wyd-db/migrations/` |
| Seeds | 7 arquivos em `crates/wyd-db/seeds/` |
| ADRs | 28 arquivos `adr-*.md` em `wyd-docs/docs/sistemas/` |
| Páginas publicadas | `wyd-docs/docs/`, validadas por `make doc-build` (Zensical `--strict`) |
| `wyd-client/tools/` | CLI `wyd-captura` restaurada em 2026-12-15 e membro do workspace (33 testes verdes); `wyd-client/files/` do cliente fica fora do git; captura A1 ainda não executada |
| `wyd-server` | login CPSock real implementado; R0 removeu as reservas `config`/`auth`; mundo, personagem e sessão continuam fora |
| `wyd-ops/` | só Dockerfiles e `scripts/`; não há CLI da ferramenta nem perfil de Compose de verificação documental |
| Hooks de sessão | configuração local do cliente Freebuff |
| MCP `freebuff-memory` | grafo vazio em 2026-12-15; o servidor conectado é `freebuff-memory` |

## Pendências abertas

| Lacuna | Sistema | O que falta | Dono |
|---|---|---|---|
| `LPRT-03`, `LPRT-06` | `wyd-protocol` | captura A1 e segunda leitura; `LPRT-06` espera a captura antes do encoding | `wyd-server` + `wyd-client` |
| `LCLI-03` | `wyd-client` | primeira ficha de captura assinada (operador ≠ revisor) | produto + QA |
| `LNET-01` | `wyd-net` | medição de carga em loopback; sem valor provisório | QA + `wyd-ops` |
| `LSIM-09` | `wyd-sim` | fonte publicada do deslocamento; sem delta provisório | `wyd-sim` |
| `A11`, `A20`, `M21` | `wyd-db` | evidência externa ou registro | `wyd-db` |

As decisões de aceite e o estado dos oito planos estão em [`checklist-aceite-donos.md`](checklist-aceite-donos.md). O estado detalhado de cada sistema está em `<sistema>/lacunas.md` §1.
