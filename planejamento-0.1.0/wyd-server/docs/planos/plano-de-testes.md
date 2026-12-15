> Pergunta: "como o `wyd-server` prova composição, prontidão e encerramento sem perder estado?"
> Público: QA e desenvolvedor do `wyd-server`
> Dono: equipe do wyd-server
> Base: `AGENTS.md` §8; `wyd-server-0.1.0.md` §6; `wyd-protocol/docs/planos/plano-de-testes.md` (molde, não conteúdo)
> Revisado em: 2026-12-15

**Estado:** ativo (2026-12-15); os alvos existem e rodam no workspace.

## Pirâmide e alvos

| Nível | Alvo | O que prova | Dado |
|---|---|---|---|
| Unitário | `src/**` (`#[cfg(test)]`) | canal, token, health, feature flag, validação, recusa tipada do login, regras puras de `dominio/`, casos de uso de `aplicacao/` com dublês, preparo de contas/`--ready` e motor do core na composição | memória |
| Contrato | `tests/contrato.rs` (`status`, `monitoramento`, `dominio`, `adaptadores`, `importacao`) | corpo do `serv00.htm`, sonda UDP, métricas, alvos do Compose, canais/contas/DSN/`--ready` da R5, URLs de métricas do portal e de controle dos canais da R6, fronteira pura de `src/dominio/`, camadas `aplicacao/`/`porta/`, módulos da R4, ligação do core, teto de 300 linhas em `src/` e grafo de importação entre camadas | arquivo e tabela versionados |
| Integração | `tests/integracao.rs` (`controle_http`, `http_status`, `ecap`, `peer_a1`) | listeners em `127.0.0.1` | socket local |
| Sistema | `tests/sistema.rs` (`delivery`) | dreno de `ops.delivery_queue` em PostgreSQL 17 | banco com a série |
| E2E | `tests/e2e.rs` (`processo`, `composicao`, `login_do_binario`, `login_dois_canais`; apoio `login_comum`) | binário real: `/health`, restart, tick do core no início, login em instância única e nos dois canais com portas distintas, além de `/ready`, `/metrics` e controle kick/broadcast nos dois canais | processo filho |
| Propriedade | (n/a) | — | — |

Fechado em 2026-12-11: quatro alvos. Os dez arquivos soltos viraram assuntos, e cada alvo diz o nível
que ele prova.

**Medido em 2026-12-15 (`V`):** 19 arquivos em `crates/wyd-server/tests/` (alvos `contrato`, `e2e`, `integracao` e `sistema`); `tests/contrato/dominio.rs` guarda a fronteira pura de `src/dominio/` e as bordas de `aplicacao/`/`porta/` (3 testes da `R3`); `tests/contrato/adaptadores.rs` (4 testes da `R4`/`R5`/`R7`) confere os módulos da árvore (inclui `bootstrap/contas.rs`), `wyd-core` na composição, a ausência dos módulos antigos e reprova qualquer `.rs` de `src/` acima de 300 linhas pelo nome do módulo; `tests/contrato/importacao.rs` (2 testes da `R7`) guarda o grafo de importação entre camadas e reprova uma árvore sintética com import proibido; `tests/contrato/monitoramento.rs` confere os dois canais, contas, feature flags, DSN `wyd_game` e `--ready` no Compose/Dockerfile, e na `R6` a URL de métricas do portal e as URLs de controle dos dois canais (19 testes de contrato no total); `tests/e2e/login_do_binario.rs` cobre os quatro casos do login CPSock real em instância única; `tests/e2e/login_dois_canais.rs` sobe os canais 1 e 2 como processos distintos, com portas efêmeras e o mesmo arquivo de contas, e prova credencial certa/errada, conta inexistente, seleção tolerada, recusas de estado inválido, health/ready/métricas 200, kick/broadcast 200 e 401 com token errado nos dois canais; `tests/e2e/login_comum.rs` centraliza os helpers de login usados pelos dois e2e; `tests/e2e/processo.rs` prova `event=start` com `core_tick=1`; `tests/e2e/composicao.rs` prova que cada conexão avança um tick do core e que o restart drena a fila, esperando eventos na fila em vez de `sleep`; `tests/sistema/delivery_pg.rs` é o alvo PostgreSQL (feature `pg`). 158 testes verdes no crate (113 lib, 0 main, 19 contrato, 8 e2e, 18 integração; `pg` desligado), dos quais 20 são unitários do domínio e 14 são testes de casos de uso da aplicação com dublês.

A `R3` cobriu os quatro casos de uso com dublês em `src/aplicacao/` (aceite e recusa de login, versão fora do gate, sessão inválida; controle com fila/auditoria falsas, corpo grande, token, papel, corpo inválido e fila indisponível; dreno com lote e erro do repositório; status com métricas falsas) e ligou `/serv00.htm` ao `PublicarStatus`, provado também em `tests/integracao/http_status.rs` com o `ServiceMetrics` real.

A `R4` moveu adaptadores e bootstrap para `adaptador/`, `infra/` e `bootstrap/` sem mudar os bytes do login nem as rotas; os caminhos `cpsock`, `http`, `arquivo`, `memoria`, `postgres`, `ecap` e `peer` foram atualizados nos testes e binários, e a guarda de `tests/contrato/adaptadores.rs` fixa o teto de 300 linhas e a ligação do `wyd-core` em `bootstrap/composicao` (`MotorDoCanal`). A revisão da `R4` removeu reexports e funções públicas sem uso, corrigiu a checagem de registro truncado no `wydcap` e adicionou 4 testes de erro do formato (versão, cabeçalho e registro truncados e CRC); o `Simulacao` usa cena 0×0 até o catálogo de mapas, e mundo jogável não é prometido por estes testes.

A `R5` prova o processo e o Compose: 6 testes unitários em `bootstrap/contas` cobrem geração do arquivo `login:hash-argon2id`, preservação de arquivo existente, arquivo vazio, credencial ausente, usuário inválido e a flag de login (desligado não cria; ligado gera); 2 testes de parsing e 1 de `--ready` cobrem as sondas; o contrato de `monitoramento.rs` lê o Compose/Dockerfile. A prova de stack é o `docker compose up -d` observado com os cinco serviços healthy e sem restart loop, com `db-init` concluído e os dois processos usando `--ready` no healthcheck.

A `R6` prova a stack real de ponta a ponta: login CPSock correto/errado e conta inexistente nos dois canais (`WYD_E2E_ANEXAR=1` em `127.0.0.1:8281` e `127.0.0.1:8282`); de dentro da rede (`docker exec wyd-portal-1 node`), `/health` e `/ready` dos dois canais responderam 200, `/metrics` dos dois respondeu 200 com `wyd_server_uptime_seconds` e `wyd_server_channels_published`, `POST /internal/v1/control` de kick e broadcast respondeu 200 `{"delivered_to":1}` nos dois canais, e `/admin/monitoramento/jogadores` respondeu 200 sem “Não medido” com as métricas reais (sessão temporária criada e revogada via gateway). O e2e `login_dois_canais.rs` passou a cobrir health/ready/métricas/controle nos dois canais e o contrato `monitoramento.rs` ganhou a guarda das URLs de métricas/controle. A captura real (`LCLI-03`, `LPRT-03`, `LPRT-06`) continua fora desta prova.

A `R7` fechou as guardas de arquitetura: `tests/contrato/importacao.rs` (2 testes) reprova imports de
`crate::` fora das camadas permitidas e uma árvore sintética inválida; `tests/contrato/adaptadores.rs`
(4 testes) prova que a guarda de teto reprova pelo nome do módulo acima de 300 linhas em árvore
sintética e mantém todo o `src/` dentro do teto. O `.env.example` foi revisado e as páginas, métricas
e este plano foram atualizados; nenhum CI foi alterado.

## O que cada teste precisa provar

1. **Composição:** um binário, um processo por canal; dois canais isolados.
2. **`ready`:** 200 só com socket + banco + tick; senão 503.
3. **Controle:** 401 sem token; 503 processo caído; 200 com `delivered_to`.
4. **Shutdown:** `SIGTERM` drena e persiste, sem perda silenciosa.
5. **ECAP:** captura local em loopback; não exposto externamente.
6. **Sem PII em log:** varredura de log.

## Isolamento

- Testes Rust com `cargo test`; processo efêmero por teste.
- Fixtures por factory; nenhum id mágico.
- Proibido `sleep` como sincronização.
- Cobertura mínima de 85% por capacidade.

## Comandos

```bash
cargo test -p wyd-server --all-targets
cargo llvm-cov -p wyd-server --fail-under-lines 85
```

## CI, cobertura e monitoramento

- **CI:** o job `esqueleto` de `.github/workflows/ci.yml` roda, para cada crate da matriz, `cargo fmt --check`, `clippy --all-targets -- -D warnings` e `cargo test --locked` (action `testes-rust`); o `cargo deny check` roda no job `audit e deny`.
- **Cobertura:** o alvo é 85% por capacidade, medido na verificação do sistema; nenhum job mede cobertura deste crate — o job `coverage-db` cobre `wyd-db` com PostgreSQL 17 e piso de 85% de linha (desde 2026-12-07) e o `cobertura` cobre `wyd-launcher` com o mesmo piso (medido em 2026-11-29). Cobertura de linha não substitui os comportamentos listados acima; `#[ignore]` exige issue dona e prazo.
- **Monitoramento:** `/health`, `/ready`, `/metrics`, resultado do shutdown e drenagem. Alerta em `ready` diferente de 200 e em perda de drenagem; log sem payload/PII.
- **Critério verificável:** o comando de teste e a verificação de documentação exit 0; nenhuma falha é mascarada por `| tail`, `--no-fail-fast` ou `SKIP` silencioso.

## Critério de saída da `0.1.0`

Todos os testes de composição, ready, controle e shutdown verdes; `LSRV-01`–`LSRV-05` implementadas; A1 com captura; nenhuma lacuna de prova aberta. `LSRV-05` (peer) segue dependente da captura.
