# ADR-OPS-0014 — Telemetria e tracing (adoção da decisão `0018` do legado)

> Pergunta: \"por que a `0.1.0` tem métricas parciais e nenhum contrato de telemetria, e como isso se verifica?\"
> Público: Arquitetura, `wyd-ops` e todos os sistemas
> Dono: equipe do `wyd-ops` (com aprovação de arquitetura)
> Base: `deprecated/docs/arquitetura/adr/0018-telemetria-tracing.md`; `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §6 (Q-6); `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`
> Revisado em: 2026-12-05

**Estado:** proposto (2026-12-07) — aceito em 2026-12-06; sem implementação concluída (issue #404 aberta) — **adota** a decisão do `deprecated` (`0018`, nível 4, `H`), aprovada pelo dono em 2026-12-06.
**Implementação:** [#404](https://github.com/lucascantarelli/wyd/issues/404)

## Contexto

O `deprecated` decidiu um modelo de **telemetria e tracing** (`H`: leitura do ADR `0018`). A `0.1.0` tem
`metrics`/`observability` em `server`, `net`, `admin`, `core`, mas **sem contrato (O2)** e **sem medição
de complexidade/carga** (Q-6, `V`, 2026-12-05).

Medição (`V`, 2026-12-05):

| Fato | Medição |
|---|---|
| Módulos de métricas | `metrics`/`observability` em `server`, `net`, `admin`, `core` |
| Contrato de telemetria (O2) | **só na forma** (`OPS-03.2`) |
| Medição de complexidade/carga | **Parcial** (`status-planejamento.md` §2 item 17) |
| ADR de telemetria na `0.1.0` | **nenhum** |

## Decisão

A `0.1.0` **propõe adotar um contrato de telemetria e tracing** (O2) com métricas mínimas por serviço
e medição de carga/complexidade, em vez de métricas ad hoc por crate.

## Consequências

- **Positivas:** torna \"baixa complexidade\" uma afirmação com número; alinha com `ADR-OPS-0010` (gate).
- **Negativas/custos:** exige definição de métricas e teste de carga antes de código.
- **O que muda nos outros sistemas:** todos os crates passam a emitir o contrato; `wyd-ops` agrega.
  Nenhum contrato de fio muda.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Métricas ad hoc por crate | é o estado atual, sem comparação entre serviços |
| Só no `wyd-server` | deixa `net`/`admin`/`core` sem visibilidade |
| Manter como está e não registrar | deixa Q-6 como afirmação sem número |

## Como verificar

```bash
# 1. estado atual: métricas dispersas, sem contrato O2
grep -rn 'metrics\|observability\|tracing' crates/*/src --include='*.rs' | wc -l
grep -rn 'O2\|telemetria' planejamento-0.1.0/wyd-ops/docs --include='*.md' | head

# 2. medição de complexidade
grep -n 'complexidade\|carga' planejamento-0.1.0/status-planejamento.md | head
```

A decisão entra em vigor quando existir documento de contrato O2 com métricas mínimas e teste de carga.

## Referências

- `deprecated/docs/arquitetura/adr/0018-telemetria-tracing.md` (nível 4, `H`).
- `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §6 (Q-6).
- `ADR-OPS-0010` (camada única de gate).
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1.
- OpenWYD OW-5 (mTLS no link interno) — candidato relacionado, não coberto por esta ADR.
