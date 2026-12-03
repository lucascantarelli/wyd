# wyd-server 1.0.0 — abertura do planejamento

> Pergunta: "como o processo do servidor é composto, o que ele expõe para operação e o que falta para começar o código?"
> Público: Produto, arquitetura e equipe do `wyd-server`
> Dono: equipe do `wyd-server`
> Base: `wyd-admin/docs/arquitetura/autenticacao-e-controle.md` §3 (`LAC-ADM-03`); `wyd-portal/docs/arquitetura/fronteira.md` §3; `AGENTS.md` §6; `docs/specs/endpoint-de-captura.md`
> Revisado em: 2026-11-29
>
> Estado do conjunto: [`status-planejamento.md`](../status-planejamento.md) · decisões do dono:
> [`pauta-de-decisoes-pendentes.md`](../wyd-ops/docs/pauta-de-decisoes-pendentes.md) · inventário de
> issues: [`github-mapping.md`](../wyd-ops/docs/github-mapping.md) · lacunas: [`lacunas.md`](lacunas.md)
> (`V`, 2026-11-29).

**Estado:** proposto (2026-11-22). Abertura inicial: fronteira, contratos e lacunas nomeadas.
**Esqueleto com sondas**: `crates/wyd-server` tem `Cargo.toml`, `src/lib.rs`, `src/main.rs` e dez módulos
reservados; o que responde hoje é `/health`/`/ready` (`src/health/mod.rs`), sem `EPROD` nem `ECAP`. Os
**7 `RF-SRV` + 6 `RNF-SRV`** estão em `docs/specs/requisitos.md` (`V`, 2026-11-29). O plano nasce com **uma obrigação já
decidida por outro sistema** — o endpoint de controle — e cinco lacunas, **todas fechadas em
2026-11-23**, inclusive o peer de captura A1 (`LSRV-05`).

## 1. O que ele faz

Compõe o processo do servidor e roda **um processo por canal**: abre o bind do CPSock, monta o
`wyd-net` sobre o `wyd-core`, publica saúde e prontidão para `wyd-ops` e recebe comando
administrativo. É o dono da topologia — quem sobe, em que porta, com que canal — e do ciclo de vida
do processo, não da regra de jogo.

## 2. O que ele **não** faz

| Fora | Dono |
|---|---|
| codec, opcode e layout do fio | `wyd-protocol` |
| socket, timeout e rate-limit | `wyd-net` |
| tick, combate, cena e IA | `wyd-core` / `wyd-sim` |
| SQL, migrations e transação | `wyd-db` |
| escrita administrativa e auditoria | `wyd-admin` |
| patch e manifesto do cliente | `wyd-launcher` / `wyd-client` |
| deploy, imagem e monitoramento | `wyd-ops` |

## 3. Contratos

| # | Contrato | Direção | Forma | Garantia | Dono | Estado |
|---|---|---|---|---|---|---|
| S1 | controle administrativo (`kick`, `broadcast`) | server ← `wyd-admin` | `POST /internal/v1/control`, `200` com `{delivered_to}` | **sem ack, sem escrita** no admin; `503` se o processo caiu | `wyd-server` (forma), `wyd-admin` (elo) | **decidido** (`LAC-ADM-03`) |
| S2 | autenticação do elo de controle | server verifica | segredo próprio `WYD_SERVER_CONTROL_TOKEN` | `401` sem ele; segredo distinto do portal → admin | `wyd-ops` (emissão) | **decidido** (`LAC-ADM-03` §3.3) |
| S3 | saúde e prontidão | `wyd-ops` ← server | `GET /health`, `GET /ready` | `200` só com socket + banco + tick; `503` sem detalhe interno | `wyd-ops` | **decidido** (`LSRV-03`) |
| S4 | métricas para o portal (NOC) | `wyd-portal` ← `/metrics` | Prometheus, coletado por `wyd-ops` | amostra com instante; sem série no banco | `wyd-ops` | **decidido** (`LAC-POR-06`) |
| S5 | composição net + core | server monta | um binário, um processo por canal | uma porta por canal, sem estado global entre canais | `wyd-server` | **decidido** (`LSRV-01`, `LSRV-02`) |
| S6 | mapa canal → URL de controle | configuração de deploy | `WYD_SERVER_CONTROL_URLS` | muda com a topologia, não com o jogador | `wyd-ops` | **decidido** (`LAC-ADM-03` §3.3) |
| S7 | captura local (`ECAP`) | CLI de `wyd-client` → endpoint local | TCP em loopback, uma conexão, bruto `.wydcap`; separado de `EPROD` | sem produção; peer de A1 vem da opção A, porque a condição de C foi reprovada (`LSRV-05`, §9.1) | `wyd-server` (endpoint), `wyd-client` (CLI) | **A1 autorizada em 2026-11-23; implementação pendente** (`docs/specs/endpoint-de-captura.md`) |

**Organização (D-04 = A): fechada em 2026-11-25.** A auditoria (`wyd-ops/auditoria-de-organizacao.md`) listava para este sistema: árvore de `src/`/`tests/` ausente, `RF-SRV` não numerados, plano de teste próprio ausente, roadmap parcial. Fechado em 2026-11-25 com `src/.gitkeep` + `tests/.gitkeep`, `docs/arquitetura/componentes.md`, `docs/planos/plano-de-testes.md`, `docs/specs/requisitos.md` (7 `RF-SRV` + 6 `RNF-SRV`) e `docs/roadmap/` (index.md + roadmap.md com DoD por fatia). `LSRV-01`–`LSRV-05` fechadas; implementação e captura pendentes. `LSRV-05` (peer) segue dependente da captura.

## 4. Estado medido (`V`, 2026-11-22; páginas recontadas em 2026-11-29)

| Medida | Valor | Comando |
|---|---:|---|
| Páginas de planejamento | 14 | `find planejamento-1.0.0/wyd-server -name '*.md'` (2026-11-29) |
| Arquivos de código | 14 | `find crates/wyd-server -type f` sem `target/` (2026-11-29): `Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `src/main.rs` e 10 módulos reservados |
| Endpoints implementados | 2 | `/health` e `/ready` (`src/health/mod.rs`, 2026-11-29); `EPROD` e `ECAP` continuam propostas |
| Issues no GitHub | 4 abertas | `gh issue list --label area/wyd-server --state all`, 2026-11-29 (4 abertas, 0 fechadas) |
| Boot do peer legado | sobe em loopback, mas não reproduz de clone limpo | `docs/specs/endpoint-de-captura.md` §9.1 (2026-11-23) |

## 5. O que falta

Nenhuma lacuna aberta. `LSRV-05` fechou em 2026-11-23 na **opção C, com quarentena**, mas a medição do
peer **reprovou a condição**: clone limpo não tem o servidor legado, o boot exige `MIGRATIONS_DIR`
manual e o gate compilado espera 12000 contra o cliente 7640/7662. **A1 passa a depender da opção A** —
peer do `wyd-server` no passo 0, com `ECAP` e CLI —, conforme a contingência de `Q-SRV-5`. O `ECAP`
segue especificado em [`docs/specs/endpoint-de-captura.md`](docs/specs/endpoint-de-captura.md) e sem
código. **A1 foi autorizada em 2026-11-23 (resposta A):** o recorte é peer da opção A com handshake mínimo
local, `ECAP`, CLI e captura; nenhuma lacuna fecha com a autorização. O que falta em `LSRV-01`–`LSRV-05`
é implementação e captura, não decisão.

## 6. Gate para sair do papel

1. `LSRV-01`–`LSRV-04` decididas em 2026-11-23: dois canais, `ready` com socket + banco + tick e
   shutdown drenando/persistindo; falta implementar o processo, o teste de isolamento e o shutdown.
2. Endpoint de controle especificado com o formato do pacote de broadcast (`wyd-protocol`).
3. `Q-SRV-5` respondida em 2026-11-23 (C, com quarentena) e a condição **reprovada** na medição: A1
   depende da opção A, com o peer do próprio `wyd-server`; versão e hash do peer legado ficam
   registrados em `docs/specs/endpoint-de-captura.md` §9.1 como evidência do descarte.
4. Desenho do `ECAP` fechado e implementação do recorte A1 entregue em 2026-12-03 (ECAP, peer e CLI); `EPROD` continua separado e não implementado. A spec ainda é `proposta` como documento; a captura real e a segunda leitura continuam pendentes.
5. `RF-SRV` numerados com critério verificável, incluindo `503` sem escrita.
6. Árvore de `src/` e `tests/` planejada; teste de dois canais isolados.
7. Plano de encerramento: `SIGTERM` drena e persiste, sem perda silenciosa.

## 7. Próximas páginas
`docs/arquitetura/fronteira.md`, `docs/arquitetura/topologia-de-canais.md`,
`docs/specs/endpoint-de-captura.md` (implementação `V`; captura real pendente) e `docs/roadmap/` com DoD e a issue do `ECAP` (ainda não criada).
O peer de A1 vem da opção A (`Q-SRV-5`): a condição de C foi medida e reprovada em 2026-11-23, com
versão e hash do legado na ficha de §9.1; falta implementar o peer, o `ECAP` e a CLI.

A fatia mínima que serve de gate à onda C — login, entrada no mundo e um passo — já está escrita como proposta
em [`docs/planos/esqueleto-de-ponta-a-ponta.md`](docs/planos/esqueleto-de-ponta-a-ponta.md) (`P`, 2026-11-23):
7 mensagens mínimas, 5 cenários/6 capturas, 7 goldens e os critérios C1–C7. Ela não muda o gate deste
plano; `LSRV-01`–`LSRV-05` estão decididas, e o passo 0 depende da implementação do processo, do `ECAP`
e de `LPRT-03`; o peer de A1 é o da opção A desde 2026-11-23.
