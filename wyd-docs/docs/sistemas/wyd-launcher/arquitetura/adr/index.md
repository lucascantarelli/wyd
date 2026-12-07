# ADRs — `wyd-launcher`

> Pergunta: "quais decisões estruturais do `wyd-launcher` estão registradas como ADR e em que estado?"
> Público: Arquitetura, desenvolvimento e operação
> Dono: equipe do `wyd-launcher`
> Base: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`; `docs/proposta-decisoes-launcher.md` §4
> Revisado em: 2026-12-06

**Estado:** aceito (2026-12-06)
**Ratificação (2026-12-06, GOV-02):** as linhas `aceito (2026-12-06)` deste índice acompanhavam o estado das páginas; em 2026-12-07 as decisões de 2026-12-06 sem implementação concluída voltaram a `proposto`, com a issue aberta vinculada.

Uma ADR por decisão estrutural que mude o contrato do manifesto, a fronteira de assinatura/distribuição
ou a forma de publicar patch. O estado segue `AGENTS.md` §5, item 3: `aceito` só para decisão que o dono
já aprovou; decisão sem "sim" continua em `docs/proposta-decisoes-launcher.md`.

| ID | Título | Status |
|---|---|---|
| [`ADR-LCH-0001`](adr-lch-0001-manifesto-canonico-assinado.md) | Manifesto canônico com assinatura Ed25519 destacada (`Q-LCH-1` + `Q-LCH-3` = A) | aceito (2026-11-23) |
| [`ADR-LCH-0002`](adr-lch-0002-dois-crates-irmaos.md) | Dois crates irmãos em `crates/`, não um grupo `wyd-launcher/{core,ui}` (divergência do `0030`) | aceito (2026-12-06) |
| [`ADR-LCH-0003`](adr-lch-0003-gui-tauri-v2.md) | GUI do launcher em Tauri v2 (adoção de `0007`) | aceito (2026-12-06) |

As quatro lacunas do sistema (`LLCH-01`–`LLCH-04`) fecharam por decisão em 2026-11-23 e estão em
`lacunas.md`; este índice registra a parte estrutural. Nenhuma decisão do `wyd-launcher` está aberta.

Índice global: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`.
