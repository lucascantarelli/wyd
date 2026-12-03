# WYDOPS-F2 — Ambiente

> Pergunta: "o que a fatia F2 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-ops`
> Base: `docs/roadmap/roadmap.md` fatia F2; `docs/specs/requisitos.md` (`RF-OPS-003`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-12-03

**Estado:** aceito (2026-12-02) — executado em 2026-12-03

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F2 — Ambiente
**Fase:** 2


## Contexto

A fatia F2 do `wyd-ops` cobre compose efêmero, seed, up/down e existe para
cumprir `RF-OPS-003` sem antecipar a fatia seguinte.

## Entregável

Compose efêmero, seed, up/down

## DoD

- [x] ambiente sobe/desce.
- [x] seed aplicado.
- [x] sem estado global — projeto e volume próprios (`wyd-exec156`), removidos com `down -v`.

## Fora de escopo

monitoramento

## Depende de

F0; `LBOT-01`/`LBOT-02`

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Medição de 2026-12-03, em projeto Compose isolado (`COMPOSE_PROJECT_NAME=wyd-exec156`):

| Passo | Comando | Resultado |
|---|---|---|
| sobe | `docker compose --profile db up -d --wait db` | container `healthy`; volume e rede do projeto criados |
| bootstrap | `docker compose --profile db run --rm db-init` | `apply: 6 passo(s) aplicado(s)`; `migrate: 35 aplicada(s), 0 pulada(s), 0 pendente(s)`; `db-init: migrations e seed aplicados` |
| seed | `psql ... "select count(*) from game.server_channel; select login ..."` | `3` canais e `teste01` |
| desce | `docker compose --profile db down -v` | container, rede e volume `wyd-exec156_pgdata` removidos |

O volume `wyd` de desenvolvimento existente não foi reutilizado. Um volume antigo com checksum
divergente de `0017` faz o `migrate up` recusar por drift — o comportamento seguro é recriar o volume,
não aceitar o ledger antigo.

A fatia F2 está concluída em `docs/roadmap/roadmap.md`.
