# wyd-server — visão geral

> Pergunta: "o que o `wyd-server` é, o que ele já deve ao `wyd-admin` e por onde começo a ler?"
> Público: Desenvolvedor novo, arquitetura e operação
> Dono: equipe do wyd-server
> Base: `wyd-admin/docs/arquitetura/autenticacao-e-controle.md` §3; `LAC-POR-06`; `docs/specs/endpoint-de-captura.md`
> Revisado em: 2026-12-04

**Estado:** proposto (2026-11-22); **F1–F3 implementadas** em 2026-12-04 (`V`, PR #335)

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

O canal de controle foi **decidido em 2026-11-22** (`LAC-ADM-03`, opção A): o `wyd-admin` chama
`POST /internal/v1/control` no processo do canal, autentica com segredo próprio e só grava
`released_at`/`audit_log` **depois** do ack `200` com `{delivered_to}`. Processo fora do ar é `503`
sem escrita.

**Implementado em 2026-12-04 (`V`):** `crates/wyd-server/src/control/mod.rs` atende
`POST /internal/v1/control` no mesmo listener das sondas, com `Authorization: Bearer`, recusa `401`
sem token, `403` para papel `member`, `405` para método errado, `413` acima de 8 KiB e corpo JSON
inválido `400`; o comando entra numa fila local e só então o `200 {"delivered_to":1}` é devolvido, com
ação e `x-trace-id` na auditoria (testes no módulo). O **comando ainda não é aplicado à sessão de
jogo**: a fila é drenável, mas não há consumo pelo loop de sessão. O Compose configura
`WYD_SERVER_CONTROL_URLS`/`WYD_SERVER_CONTROL_TOKEN`, e o alvo `kick_broadcast` do `wyd-admin` prova o
contrato com dublê; não há teste ponta a ponta contra um canal com jogador real.

## Como isso é provado primeiro

A primeira prova deste sistema não é uma feature: é a fatia mínima **login → entrada no mundo → um passo**,
com as mensagens, os goldens e os critérios de ponta a ponta registrados em
`planos/esqueleto-de-ponta-a-ponta.md` (`planejamento-0.1.0/wyd-server/docs/planos/esqueleto-de-ponta-a-ponta.md`) (proposta, 2026-11-23). Ela
depende do handshake provado por captura; a topologia mínima já está decidida (`LSRV-01`, `LSRV-02`),
mas enquanto `LPRT-03` não fechar, nenhum byte desta fatia é afirmável. A captura local é o `ECAP`, não
o endpoint de produção (`EPROD`): a distinção está em
`specs/endpoint-de-captura.md` (`planejamento-0.1.0/wyd-server/docs/specs/endpoint-de-captura.md`).

## O que falta

As cinco lacunas fecharam em 2026-11-23. `Q-SRV-5` foi respondida na **opção C, com quarentena**, mas a
medição do peer **reprovou a condição**: o binário legado sobe em loopback, porém não existe em clone
limpo, depende de `MIGRATIONS_DIR` manual e compila gate de versão 12000 contra o cliente 7640/7662.
**A1 passa a depender da opção A**, com o peer do próprio `wyd-server`. O `ECAP` e o peer foram
implementados em 2026-12-03 (`wyd-capture-endpoint`, `wyd-peer-a1`) e a CLI em `wyd-client/tools`
(`wyd-captura`); a implementação do recorte A1 está entregue e os testes passam. **A1 foi autorizada em
2026-11-23 (resposta A)** — captura real e segunda leitura pendentes; `LPRT-03` só fecha após a segunda
leitura, e `LPRT-06` continua nas capturas B/C.

## Limite desta documentação

- Não afirma porta, capacidade, latência ou jogadores por canal; o número de canais está decidido (`LSRV-02`).

## Decisões

As cinco lacunas fecharam em 2026-11-23: `LSRV-01` e `LSRV-02` (composição e canais), `LSRV-03`
(`ready` com socket + banco + tick), `LSRV-04` (shutdown como execução; `WYDDB-021` dona da sequência) e
`LSRV-05` (peer de A1: C com quarentena, condição reprovada em 2026-11-23; A1 depende de A e foi
autorizada na mesma data). O registro está em
`Decisões do `wyd-server`` (`planejamento-0.1.0/wyd-server/docs/proposta-decisoes-server.md`); o estado de cada lacuna continua em `lacunas.md`.

## Mapa de páginas

Este mapa garante que toda página de `docs/` seja alcançável a partir deste índice; a pasta dona continua sendo a fonte do conteúdo.

### arquitetura

- [componentes](arquitetura/componentes.md)

### arquitetura/adr

- [ADR-SRV-0001 — Captura S7 (peer de A1)](arquitetura/adr/adr-srv-0001-captura-s7.md)
- [ADRs — `wyd-server`](arquitetura/adr/index.md)

### planos

- `plano-de-testes` (`planejamento-0.1.0/wyd-server/docs/planos/plano-de-testes.md`)

### planos

- `reorganizacao-em-camadas` (`planejamento-0.1.0/wyd-server/docs/planos/reorganizacao-em-camadas.md`)
- `esqueleto-de-ponta-a-ponta` (`planejamento-0.1.0/wyd-server/docs/planos/esqueleto-de-ponta-a-ponta.md`)
- `metricas` (`planejamento-0.1.0/wyd-server/docs/planos/metricas.md`)

### specs

- `requisitos` (`planejamento-0.1.0/wyd-server/docs/specs/requisitos.md`)
