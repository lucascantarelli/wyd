# ADR-LCH-0003 — GUI do launcher em Tauri v2 (adoção de `0007`)

> Pergunta: \"por que a `0.1.0` mantém a GUI do launcher em Tauri v2, e como isso se verifica?\"
> Público: Arquitetura, `wyd-launcher` e `wyd-launcher-ui`
> Dono: equipe do `wyd-launcher` (com aprovação de arquitetura)
> Base: `deprecated/docs/arquitetura/adr/0007-gui-launcher-tauri.md`; `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §4; `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`
> Revisado em: 2026-12-05

**Estado:** aceito (2026-12-06) — **adota** a decisão do `deprecated` (`0007`, nível 4, `H`), aprovada pelo dono em 2026-12-06.
**Implementação:** [#410](https://github.com/lucascantarelli/wyd/issues/410)

## Contexto

O `deprecated` decidiu que a **GUI do launcher usa Tauri v2** (`H`: leitura do ADR `0007`). A `0.1.0`
tem `crates/wyd-launcher-ui` e o launcher em `crates/wyd-launcher`, mas **sem ADR** e sem paridade de
recursos com o launcher antigo (P1-3, `V`).

Medição (`V`, 2026-12-05):

| Fato | Medição |
|---|---|
| GUI Tauri v2 | `crates/wyd-launcher-ui` |
| Launcher | `crates/wyd-launcher` |
| ADR de GUI Tauri na `0.1.0` | **nenhum** (só `ADR-LCH-0001` manifesto, `ADR-LCH-0002` dois crates) |
| Paridade de recursos com launcher antigo | **não medida** (P1-3) |

## Decisão

A `0.1.0` **propõe adotar a GUI do launcher em Tauri v2**, mantendo os dois crates irmãos
(`ADR-LCH-0002`) e o manifesto canônico assinado (`ADR-LCH-0001`).

## Consequências

- **Positivas:** fecha a lacuna de GUI do launcher; mantém a fronteira dois crates.
- **Negativas/custos:** exige matriz de paridade de recursos (P1-3) antes de código.
- **O que muda nos outros sistemas:** `wyd-launcher-ui` consome o manifesto; `wyd-ops` publica. Nenhum
  contrato de fio muda.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| GUI nativa por SO | multiplica manutenção |
| Web app como launcher | exige runtime adicional |
| Manter como está e não registrar | deixa a GUI sem dono |

## Como verificar

```bash
# 1. crates existem
ls crates/wyd-launcher crates/wyd-launcher-ui

# 2. nenhum ADR de GUI Tauri existe hoje (prova do estado atual)
grep -rn 'Tauri' wyd-docs/docs/sistemas/wyd-launcher/arquitetura/adr --include='*.md' | grep -v 'adr-lch-0003'   # sem saída relevante

# 3. paridade de recursos
grep -rn 'paridade\|launcher' planejamento-0.1.0/wyd-launcher/docs --include='*.md' | head
```

A decisão entra em vigor quando existir ADR aceito e matriz de paridade de recursos.

## Referências

- `deprecated/docs/arquitetura/adr/0007-gui-launcher-tauri.md` (nível 4, `H`).
- `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §4.
- `ADR-LCH-0001` (manifesto canônico); `ADR-LCH-0002` (dois crates irmãos).
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1.
