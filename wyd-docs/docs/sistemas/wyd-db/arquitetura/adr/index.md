> Pergunta: "qual decisão estrutural já foi tomada, e em que estado ela está?"
> Público: Arquiteto de schema e desenvolvedor que for mexer em `crates/wyd-db/`
> Dono: equipe do `wyd-db`
> Base: —
> Revisado em: 2026-12-11

**Estado:** aceito (2026-12-06)
**Ratificação (2026-12-06, GOV-02):** as linhas `aceito (2026-12-06)` deste índice acompanhavam o estado das páginas; em 2026-12-07 as decisões de 2026-12-06 sem implementação concluída voltaram a `proposto`, com a issue aberta vinculada.

# wyd-db — decisões de arquitetura (ADR-DB)

Uma ADR por decisão estrutural que muda schema, fronteira de escrita entre schemas ou a forma de
operar o banco. O estado segue [`docs/convencoes.md`](../../convencoes.md): `proposto` é decisão
escrita aguardando aceite do dono; `aceito` é decisão vigente, e o código deve segui-la.

| # | Decisão | Estado |
|---|---|---|
| [ADR-DB-0001](adr-db-0001-provisionamento-de-papel-fora-da-serie.md) | Provisionamento de papel é fase própria, fora da série versionada | aceito |
| [ADR-DB-0002](adr-db-0002-runner-de-migrations-proprio.md) | Runner de migrations próprio, com ledger por versão | aceito |
| [ADR-DB-0003](adr-db-0003-migrations-fora-do-boot.md) | Migrations fora do boot: runner próprio por passo explícito (divergência do `0024`) | aceito (2026-12-06) |
| [ADR-DB-0004](adr-db-0004-conteudo-estatico-no-boot.md) | Conteúdo estático validado no boot (adoção da decisão `0009` do legado) | proposto (2026-12-07) |
| [ADR-DB-0005](adr-db-0005-tokio-sqlx-e-save-fora-do-tick.md) | Tokio + sqlx adotados: pool real e save fora do tick (adoção da decisão `0021`) | proposto (2026-12-07) |
| [ADR-DB-0006](adr-db-0006-camadas-e-nomes-em-portugues.md) | Camadas e nomes em português no crate (`D6` = B) | aceito (2026-12-11) |
