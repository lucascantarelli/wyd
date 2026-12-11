# WYDOPS-F3 — Monitoramento

> Pergunta: "o que a fatia F3 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-ops`
> Base: `docs/roadmap/roadmap.md` fatia F3; `docs/specs/requisitos.md` (`RF-OPS-004`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-11-25

**Estado:** aceito (2026-12-02)

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F3 — Monitoramento
**Fase:** 2


## Contexto

A fatia F3 do `wyd-ops` cobre prometheus, Loki, métricas, logs de metadados e existe para
cumprir `RF-OPS-004` sem antecipar a fatia seguinte.

## Entregável

Prometheus, Loki, métricas, logs de metadados

## DoD

- [x] métricas presentes — `GET /metrics` responde 200 com `wyd_server_uptime_seconds`, `wyd_server_channels_published`, `wyd_status_requests_total` e `wyd_status_health_failures_total`; teste HTTP em `crates/wyd-server/src/metrics/mod.rs`.
- [x] log sem payload/PII — `observability::redigir_linha` redige `payload`, `body`, `senha`, `password`, `pin`, `token`, `authorization` e `cookie`; testes unitários no módulo.

## Fora de escopo

segredos

## Depende de

F2

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F3 concluída em `docs/roadmap/roadmap.md`.

## Evidência de execução (2026-12-03)

- `cargo test --manifest-path crates/wyd-server/Cargo.toml` — testes verdes, incluindo HTTP de `/metrics` e redação de log.
- `GET http://127.0.0.1:19898/metrics` — `HTTP/1.1 200 OK`, `Content-Type: text/plain; version=0.0.4`, quatro métricas do processo.
- `docker compose --profile stack --profile monitoring -f docker-compose.yml -f docker-compose.override.yml -f docker-compose.dev.yml -f docker-compose.monitoring.yml config` — exit 0; alvos `server-canal-1:9898` e `server-canal-2:9899`.
- Stack em `docker-compose.monitoring.yml` (Prometheus, Loki, Alloy e Grafana); o contrato em `crates/wyd-server/tests/contrato/monitoramento.rs` liga cada regra a uma métrica publicada e cada alvo ao Compose.
