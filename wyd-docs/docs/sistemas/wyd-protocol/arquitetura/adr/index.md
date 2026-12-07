# ADRs — `wyd-protocol`

> Pergunta: "quais decisões estruturais do `wyd-protocol` estão registradas como ADR e em que estado?"
> Público: Arquitetura, desenvolvimento e QA de fio
> Dono: equipe do `wyd-protocol`
> Base: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`; `docs/proposta-decisoes-protocol.md` §4; `wyd-protocol-0.1.0.md` §8
> Revisado em: 2026-12-06

**Estado:** aceito (2026-12-06)
**Ratificação (2026-12-06, GOV-02):** as linhas `aceito (2026-12-06)` deste índice acompanhavam o estado das páginas; em 2026-12-07 as decisões de 2026-12-06 sem implementação concluída voltaram a `proposto`, com a issue aberta vinculada.

Uma ADR por decisão estrutural que mude o alvo do fio, a fronteira do codec ou a forma de provar o
layout. O catálogo nasceu vazio (`wyd-protocol-0.1.0.md` §8: "o `index.md` nasce sem linha") e registra
agora a primeira decisão aprovada, com a data do "sim".

| ID | Título | Status |
|---|---|---|
| [`ADR-PRT-0001`](adr-prt-0001-build-alvo-7662.md) | Build-alvo é o cliente 7662 identificado por versão e SHA-256 (`Q-PRT-1` = A) | aceito (2026-11-23) |
| [`ADR-PRT-0002`](adr-prt-0002-serializacao-manual-pacotes-cena-layout-e-checksum.md) | Serialização manual, pacotes de cena, layout por offset e checksum não rejeitante (adoção de `0005`/`0025` e OW-3/OW-4) | proposto (2026-12-07) |

`LPRT-03` e `LPRT-06` continuam bloqueadas como prova — a decisão de alvo não captura byte nenhum.
Nenhuma outra pergunta do sistema está aberta.

Índice global: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`.
