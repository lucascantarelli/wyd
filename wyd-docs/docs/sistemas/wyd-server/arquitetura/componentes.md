> Pergunta: "quais unidades de código o `wyd-server` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-server`
> Dono: equipe do wyd-server

**Estado:** proposto.

## `composition`

- **Responsabilidade:** compor `net` + `core` + dados em um processo; `main` só compõe, lê configuração e inicia o canal.
- **API:** `compose(config) -> Server`, `run`.
- **Invariantes:** um binário; um processo por canal; nenhum crate vira binário próprio; sem estado global entre canais.
- **Depende de:** `wyd-net`, `wyd-core`, `wyd-db` (adapter); a configuração é lida em `bootstrap/sondas.rs`.
- **Testes:** composição de dois canais isolados; configuração inválida recusa.
- **Risco:** alto — é a topologia.

## `channel`

- **Responsabilidade:** abrir bind do CPSock, montar net sobre core, expor porta por canal.
- **API:** `open(channel_id)`, `close`.
- **Invariantes:** uma porta por canal; canal inexistente não abre; sem estado global entre canais.
- **Depende de:** `composition`, `wyd-net`.
- **Testes:** dois canais isolados; bind em porta ocupada recusa.
- **Risco:** alto.

## `health`

- **Responsabilidade:** `GET /health` e `GET /ready` com semântica de prontidão.
- **API:** `health() -> 200`, `ready() -> 200|503`.
- **Invariantes:** `ready` só 200 com socket aceito + banco alcançável + tick rodando; senão 503 sem detalhe interno.
- **Depende de:** `wyd-net`, `wyd-db` (ping), `wyd-core` (tick).
- **Testes:** ready 503 sem banco; ready 200 com tudo.
- **Risco:** médio.

## `control`

- **Estado:** implementado em `crates/wyd-server/src/control/mod.rs` com fila em memória; o Compose
  já aponta para os dois canais e `/internal/v1/control` aceita `kick`/`broadcast`; o loop de sessão
  ainda não consome a fila.
- **Responsabilidade:** endpoint `POST /internal/v1/control` para kick/broadcast do `wyd-admin`.
- **API:** `Controle::atender(bruto) -> 200 {delivered_to} | 400 | 401 | 403 | 404 | 405 | 413 | 503`.
- **Invariantes:** segredo `WYD_SERVER_CONTROL_TOKEN`; 401 sem ele; 503 se a fila falhar; sem ack, sem escrita no admin.
- **Depende de:** `wyd-net`, `wyd-core`; token lido de `WYD_SERVER_CONTROL_TOKEN` em `Controle::do_ambiente`.
- **Testes:** `control::testes` e `tests/integracao/controle_http.rs`; 401 sem token; 200 com delivered_to.
- **Risco:** alto — superfície administrativa.

> Nota R0 (2026-12-15): as reservas de uma linha `config` e `auth` foram removidas; a configuração de
> processo mora em `bootstrap/sondas.rs` e `feature_flags.rs`, e o segredo do controle em `control`.

## `metrics`

- **Responsabilidade:** expor `/metrics` Prometheus para `wyd-ops` coletar.
- **API:** `metrics() -> text`.
- **Invariantes:** amostra com instante; sem série no banco; sem PII.
- **Depende de:** `wyd-net`, `wyd-core`, `observability`.
- **Testes:** métricas presentes.
- **Risco:** baixo.

## `lifecycle`

- **Responsabilidade:** startup, shutdown drenando, persistindo, fechando fila.
- **API:** `start`, `shutdown(signal)`.
- **Invariantes:** `SIGTERM` drena e persiste, sem perda silenciosa; `WYDDB-021` dona da sequência.
- **Depende de:** `composition`, `wyd-db`.
- **Testes:** shutdown drena; sem perda.
- **Risco:** alto.

## `capture` (ECAP)

- **Responsabilidade:** endpoint local de captura `.wydcap` em loopback, separado de `EPROD`.
- **API:** `capture(buf) -> file`.
- **Invariantes:** sem produção; peer de A1; handshake mínimo local.
- **Depende de:** `wyd-protocol`, `wyd-net`.
- **Testes:** captura local; não exposto externamente.
- **Risco:** médio.

## `observability`

- **Responsabilidade:** métricas e logs de metadados; sem payload/PII.
- **API:** `metrics`, `log_meta`.
- **Invariantes:** nunca payload/PII em log.
- **Depende de:** todas.
- **Testes:** log sem payload.
- **Risco:** baixo.

## Árvore de código e de teste

```text
src/                      # planejamento; código real mora em wyd-server/ (raiz) ou crates/wyd-server/
├── composition/          # compõe net+core+dados
├── channel/              # bind por canal
├── health/               # /health, /ready
├── control/              # endpoint de controle
├── metrics/              # /metrics
├── lifecycle/            # startup/shutdown
├── capture/              # ECAP local
└── observability/        # métricas/logs
tests/
├── unitario/            # config, auth, health
├── contrato/            # controle, composição
├── integracao/          # dois canais
├── sistema/             # shutdown, ready
├── e2e/                 # ponta a ponta
└── propriedade/         # fuzz de config
```

*Página de arquitetura. As unidades existem em `crates/wyd-server/src/` (32 `.rs`, 74 funções públicas,
14 arquivos de teste; `V`, 2026-12-15); `/internal/v1/control` aceita kick/broadcast, mas o comando
ainda não é aplicado à sessão de jogo. As reservas `config` e `auth` saíram na R0.*

## Rotas, sondas e flags (R0, 2026-12-15)

Listener das sondas (`WYD_SERVER_HEALTH_BIND`):

| Rota | Método | Caminho no código | Teste |
|---|---|---|---|
| `/health` | GET | `health::avaliar` → 200 fixo | `health::testes::health_responde_200` |
| `/ready` | GET | `health::avaliar` → 200/503 conforme `pronto` | `health::testes::ready_depende_do_estado`; **achado R0:** `bootstrap::servir_sondas` passa `pronto=true` fixo, então a prontidão socket+banco+tick ainda não é real |
| `/serv00.htm` | GET | `health::avaliar` → `status::render_status_body` | `tests/integracao/http_status.rs`, `tests/contrato/status.rs` |
| `/internal/v1/control` | POST | `control::Controle::atender` | `control::testes::*`, `tests/integracao/controle_http.rs`; **achado R0:** `FEATURE_CONTROL` é declarada, mas `bootstrap` não a consulta |
| outra rota ou método | qualquer | `health::avaliar` → 404/405 | `health::testes::rota_desconhecida_e_metodo_invalido` |

Listener de métricas (`WYD_SERVER_METRICS_BIND`): `GET /metrics` → `metrics`; `metrics::testes` cobre a rota e o 404 de outra rota.

Serviços e binários fora das sondas:

| Serviço | Entrada | Caminho no código | Flag | Teste |
|---|---|---|---|---|
| login CPSock | TCP `WYD_SERVER_CPSOCK_BIND` | `bootstrap::subir_login` → `login::servir` | `login` | `login::testes::*`, `tests/e2e/login_do_binario.rs` |
| jogo | TCP `WYD_SERVER_GAME_BIND` | `bootstrap::subir_game` → `composition::executar_em` | `game` | `composition::testes::*`, `tests/e2e/composicao.rs` |
| drenagem | worker `ops.delivery_queue` | `bootstrap::subir_delivery` → `delivery::Dreno` | `delivery` | `delivery::tests::*`, `tests/sistema/delivery_pg.rs` (PG) |
| métricas | TCP `WYD_SERVER_METRICS_BIND` | `bootstrap::subir_metricas` → `metrics::serve` | `metrics` | `metrics::testes::*` |
| ECAP | `wyd-capture-endpoint` em loopback (TCP+UDP na mesma porta) | `capture::ecap` | — | `tests/integracao/ecap.rs`; `/serv00.htm` na porta 80 quando a escuta é 8281 |
| peer A1 | `wyd-peer-a1` | `peer` | — | `tests/integracao/peer_a1.rs` |
| sonda do container | `--health` | `bootstrap::sondas::sondar_saude` | — | `health::testes::sonda_local_troca_bind_de_todas_as_interfaces` |
| hash de conta | `--hash-senha <senha>` | `login::contas::hash_de_senha` | — | `login::contas::testes::*` |

Feature flags lidas de `WYD_SERVER_FEATURES`: `login`, `game`, `metrics`, `control`, `delivery` (todas ligadas por padrão); `control` está declarada, mas não é consultada no `bootstrap` (achado R0).

Variáveis lidas pelo binário ou pelo ECAP: `WYD_SERVER_GROUP_ID`, `WYD_SERVER_CHANNEL`, `WYD_SERVER_HEALTH_BIND`, `WYD_SERVER_CPSOCK_BIND`, `WYD_SERVER_ACCOUNTS`, `WYD_SERVER_METRICS_BIND`, `WYD_SERVER_GAME_BIND`, `WYD_SERVER_CONTROL_TOKEN`, `WYD_SERVER_FEATURES`, `WYD_DB_URL_GAME`, `WYD_SERVER_DELIVERY_INTERVAL_MS`, `WYD_SERVER_DELIVERY_BATCH`, `WYD_CAPTURE_SEM_CLIENTE_SECS`, `WYD_CAPTURE_OCIOSO_SECS`, `WYD_CAPTURE_MAX_SESSAO_SECS`. Lidas por Compose, entrypoint ou `wyd-admin`, não pelo binário: `WYD_SERVER_CANAL1_PORT`, `WYD_SERVER_CANAL2_PORT`, `WYD_SERVER_METRICS_CANAL1_PORT`, `WYD_SERVER_METRICS_CANAL2_PORT`, `WYD_SERVER_LOGIN_CANAL1_PORT`, `WYD_SERVER_LOGIN_CANAL2_PORT`, `WYD_SERVER_LOGIN_USER`, `WYD_SERVER_LOGIN_PASSWORD`, `WYD_SERVER_CONTROL_URLS`. Todas estão em `.env.example` (`V`, 2026-12-15).
