# ADRs — `wyd-sim`

> Pergunta: "quais decisões estruturais do `wyd-sim` estão registradas como ADR e em que estado?"
> Público: Arquitetura, desenvolvimento e QA
> Dono: equipe do `wyd-sim`
> Base: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`; `docs/proposta-decisoes-sim.md` §4
> Revisado em: 2026-12-06

**Estado:** aceito (2026-12-06)
**Ratificação (2026-12-06, GOV-02):** as linhas `aceito (2026-12-06)` deste índice acompanhavam o estado das páginas; em 2026-12-07 as decisões de 2026-12-06 sem implementação concluída voltaram a `proposto`, com a issue aberta vinculada.

Uma ADR por decisão estrutural que mude a aritmética do cálculo, o formato dos vetores ou o contrato
`sim` → `core`. Decisão aprovada vira ADR `aceito`; decisão sem "sim" do dono continua em
`docs/proposta-decisoes-sim.md` (`AGENTS.md` §5, item 3).

| ID | Título | Status |
|---|---|---|
| [`ADR-SIM-0001`](adr-sim-0001-aritmetica-inteira-em-bps.md) | Aritmética inteira em bps, arredondamento único, `f64` só em exibição (`Q-SIM-4` = A) | aceito (2026-11-23) |
| [`ADR-SIM-0002`](adr-sim-0002-compatibilidade-lvdif-2-3.md) | Compatibilidade `lvdif` 2/3 (adoção da decisão `0031`) | proposto (2026-12-07) |
| [`ADR-SIM-0003`](adr-sim-0003-rng-de-paridade.md) | RNG de paridade (adoção de OW-2) | proposto (2026-12-07) |

As quatro lacunas (`LSIM-01`–`LSIM-04`) fecharam por decisão em 2026-11-23 e estão em `lacunas.md`;
escrever fórmulas, vetores e fixtures continua pendente de implementação. Nenhuma pergunta do sistema
está aberta.

Índice global: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`.
