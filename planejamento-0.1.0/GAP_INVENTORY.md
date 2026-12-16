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
| `wyd-launcher` | `L0`, `L1`, `L2`, `L3`, `L4`, `L5` e `L6` executados em 2026-12-15: 68 `.rs` em `src/` (7 em `api/`, 736 linhas), 22 `.rs` de teste, 158 testes verdes (67 lib, 11 unidade, 52 contrato, 28 integração) + 21 da UI; `modelo/`, `dominio/` e `aplicacao/` puros sobre portas, fachadas preservam a API, `adaptador/` contém HTTP, arquivo, processo, relógio e formatos `serverlist`/`Config.bin`/`WYT`, `api/` é a fronteira fina da UI (`Api::com_portas`, `ErroApi`, `Progresso`/`PlanoAtualizacao` tipados) e a UI importa só `wyd_launcher::api`, sem `TrustStore`/`verify`/`patch::aplicar`; `contrato/modelo_dominio.rs`, `contrato/aplicacao.rs`, `contrato/adaptadores.rs`, `contrato/interface.rs` e `contrato/importacao.rs` guardam pureza, casos de uso com dublês, portas, fronteira da UI e importação/teto de 300 por nome; `modelo/configuracao/`, `dominio/verificacao/` e `dominio/assinatura/` foram divididos em 14 módulos ≤300 (maior `dominio/canonizacao.rs`, 262); `L6` concluída; próximo item `U1` da UI; `Q-LC-1`/`Q-LC-2` aguardam captura do cliente; instalador/updater não existem |
| `wyd-server` | login CPSock real implementado e provado nos dois canais com recusa de credenciais/estado inválidos (`tests/e2e/login_dois_canais.rs`, 2026-12-15); R0/R1 removem as reservas `config`/`auth` e corrigem prontidão/controle; R2 extraiu o domínio puro (`dominio/{canal,sessao,login,controle,entrega}` sem `tokio`/`sqlx`/`std::env`); R3 criou `aplicacao/` (4 casos de uso) e `porta/` (5 contratos) com adaptadores injetados e guarda em `tests/contrato/dominio.rs`; R4 moveu adaptadores para `adaptador/` e separou `infra/` e `bootstrap/`, ligou `wyd-core` em `bootstrap/composicao` (`MotorDoCanal`, tick de boot e por conexão) e fechou todos os `.rs` em até 300 linhas com guarda em `tests/contrato/adaptadores.rs`; revisão da R4 removeu reexports/funções públicas sem uso e corrigiu o truncamento de registro do `wydcap` (4 testes de erro); R5 prepara contas no bootstrap, usa `--ready` no healthcheck e liga os canais no Compose a `db-init`/DSN `wyd_game`; R6 provou na stack real o login correto/errado nos dois canais, health/ready/métricas e controle kick/broadcast 200 de dentro da rede e o monitoramento do portal sem “Não medido”, com e2e dos dois canais e contrato do Compose ampliados; R7 fechou o teste de importação entre camadas e a guarda de 300 linhas reprovando pelo nome do módulo, revisou o `.env.example` e atualizou métricas, plano de testes e páginas; 158 testes verdes; R0–R7 aplicados; mundo, personagem e sessão persistida continuam fora; `LCLI-03`, `LPRT-03` e `LPRT-06` seguem abertas |
| `wyd-ops/` | só Dockerfiles e `scripts/`; não há CLI da ferramenta nem perfil de Compose de verificação documental |
| Hooks de sessão | configuração local do cliente Freebuff |
| MCP `freebuff-memory` | grafo ativo em 2026-12-15 com `projeto:WYD`, `revisao:2026-12-15` e sistemas; o servidor conectado é `freebuff-memory` |

## Pendências abertas

| Lacuna | Sistema | O que falta | Dono |
|---|---|---|---|
| `LPRT-03`, `LPRT-06` | `wyd-protocol` | captura A1 e segunda leitura; `LPRT-06` espera a captura antes do encoding | `wyd-server` + `wyd-client` |
| `LCLI-03` | `wyd-client` | primeira ficha de captura assinada (operador ≠ revisor) | produto + QA |
| `LNET-01` | `wyd-net` | medição de carga em loopback; sem valor provisório | QA + `wyd-ops` |
| `LSIM-09` | `wyd-sim` | fonte publicada do deslocamento; sem delta provisório | `wyd-sim` |
| `A11`, `A20`, `M21` | `wyd-db` | evidência externa ou registro | `wyd-db` |

As decisões de aceite e o estado dos oito planos estão em [`checklist-aceite-donos.md`](checklist-aceite-donos.md). O estado detalhado de cada sistema está em `<sistema>/lacunas.md` §1.
