# wyd-server — visão geral

> Pergunta: "o que o `wyd-server` é, o que ele já deve ao `wyd-admin` e por onde começo a ler?"
> Público: Desenvolvedor novo, arquitetura e operação
> Dono: equipe do wyd-server

**Estado:** plano de camadas concluído (2026-12-15); `R0`–`R7` aplicados, com `tests/contrato/importacao.rs`, guarda de 300 linhas reprovando pelo nome do módulo, `.env.example` revisado e 158 testes verdes.

O `wyd-server` compõe o processo do servidor e roda **um processo por canal**: abre o bind do CPSock,
monta o `wyd-net` sobre o `wyd-core`, publica saúde e prontidão e recebe comando administrativo. É
o dono da topologia e do ciclo de vida do processo; a regra de jogo é do `wyd-core`.

## O que ele não faz

| Fora | Dono |
|---|---|
| byte, opcode, encoding | `wyd-protocol` |
| socket, timeout, rate-limit | `wyd-net` |
| tick, combate, cena | `wyd-core` / `wyd-sim` |
| SQL e migrations | `wyd-db` |
| auditoria e escrita administrativa | `wyd-admin` |

## A obrigação que ele já tem

O canal de controle foi **decidido** (`LAC-ADM-03`, opção A): o `wyd-admin` chama
`POST /internal/v1/control` no processo do canal, autentica com segredo próprio e só grava
`released_at`/`audit_log` **depois** do ack `200` com `{delivered_to}`. Processo fora do ar é `503`
sem escrita.

**Implementado (`V`):** `crates/wyd-server/src/adaptador/entrada/http/controle.rs` atende
`POST /internal/v1/control` no mesmo listener das sondas, com `Authorization: Bearer`, recusa `401`
sem token, `403` para papel `member`, `405` para método errado, `413` acima de 8 KiB e corpo JSON
inválido `400`; o comando entra numa fila local e só então o `200 {"delivered_to":1}` é devolvido, com
ação e `x-trace-id` na auditoria (testes no módulo). O **comando ainda não é aplicado à sessão de
jogo**: a fila é drenável, mas não há consumo pelo loop de sessão. O Compose configura
`WYD_SERVER_CONTROL_URLS`/`WYD_SERVER_CONTROL_TOKEN`, e o alvo `kick_broadcast` do `wyd-admin` prova o
contrato com dublê. Na R6 (2026-12-15), o elo HTTP foi provado de ponta a ponta nos dois processos da
stack: `kick` e `broadcast` responderam 200 `{"delivered_to":1}` de dentro da rede, assim como `/health`,
`/ready` e `/metrics`; ainda não há jogador real consumindo a fila de comandos. O Compose sobe os dois
canais com `bootstrap/contas` preparando o arquivo de dev, `WYD_DB_URL_GAME` (`wyd_game`) para o dreno e
healthcheck real em `--ready`; `docker compose up -d` deixa os cinco serviços healthy, e a página de
monitoramento do portal respondeu 200 sem “Não medido” consumindo `WYD_OPS_METRICS_URL` real (R6).

## Como isso é provado primeiro

A primeira prova deste sistema não é uma feature: é a fatia mínima **login → entrada no mundo → um passo**,
com as mensagens, os goldens e os critérios de ponta a ponta registrados em
`planos/esqueleto-de-ponta-a-ponta.md` (`planejamento-0.1.0/wyd-server/docs/planos/esqueleto-de-ponta-a-ponta.md`). Ela
depende do handshake provado por captura; a topologia mínima já está decidida (`LSRV-01`, `LSRV-02`),
mas enquanto `LPRT-03` não fechar, nenhum byte desta fatia é afirmável. A captura local é o `ECAP`, não
o endpoint de produção (`EPROD`): a distinção está em
`specs/endpoint-de-captura.md` (`planejamento-0.1.0/wyd-server/docs/specs/endpoint-de-captura.md`).

## O que falta

As cinco lacunas fecharam. `Q-SRV-5` foi respondida na **opção C, com quarentena**, mas a
medição do peer **reprovou a condição**: o binário de referência sobe em loopback, porém não existe em clone
limpo, depende de `MIGRATIONS_DIR` manual e compila verificação de versão 12000 contra o cliente 7640/7662.
**A1 passa a depender da opção A**, com o peer do próprio `wyd-server`. O `ECAP` e o peer foram
implementados (`wyd-capture-endpoint`, `wyd-peer-a1`); a CLI `wyd-captura` foi restaurada em
`wyd-client/tools/` em 2026-12-15; a implementação do recorte A1 está entregue e os testes passam. **A1 foi autorizada (resposta A)** — captura real e segunda leitura pendentes; `LPRT-03` só fecha após a segunda
leitura, e `LPRT-06` continua nas capturas B/C.

## Limite desta documentação

- Não afirma porta, capacidade, latência ou jogadores por canal; o número de canais está decidido (`LSRV-02`).

## Decisões

As cinco lacunas fecharam: `LSRV-01` e `LSRV-02` (composição e canais), `LSRV-03`
(`ready` com socket + banco + tick), `LSRV-04` (shutdown como execução; `WYDDB-021` dona da sequência) e
`LSRV-05` (peer de A1: C com quarentena, condição reprovada; A1 depende de A e foi
autorizada). O registro está em
Decisões do `wyd-server` (`planejamento-0.1.0/wyd-server/docs/proposta-decisoes-server.md`); o estado de cada lacuna continua em `lacunas.md`.

## Mapa de páginas

Este mapa garante que toda página de `docs/` seja alcançável a partir deste índice; a pasta dona continua sendo a fonte do conteúdo.

### arquitetura

- [componentes](arquitetura/componentes.md)

### arquitetura/adr

- [ADR-SRV-0001 — Captura S7 (peer de A1)](arquitetura/adr/adr-srv-0001-captura-s7.md)
- [ADRs — `wyd-server`](arquitetura/adr/index.md)

### planos

- `plano-de-testes` (`planejamento-0.1.0/wyd-server/docs/planos/plano-de-testes.md`)
- `reorganizacao-em-camadas` (`planejamento-0.1.0/wyd-server/docs/planos/reorganizacao-em-camadas.md`)
- `esqueleto-de-ponta-a-ponta` (`planejamento-0.1.0/wyd-server/docs/planos/esqueleto-de-ponta-a-ponta.md`)
- `metricas` (`planejamento-0.1.0/wyd-server/docs/planos/metricas.md`)

### specs

- `requisitos` (`planejamento-0.1.0/wyd-server/docs/specs/requisitos.md`)
