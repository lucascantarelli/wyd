# ADR-CORE-0003 — ECS manual diferido, IA determinística e `core` consumindo `wyd-sim` (adoção de `0004`/`0016`/`0029`)

> Pergunta: \"por que a `0.1.0` adia o ECS manual, mantém IA determinística e faz o `core` consumir a matemática do `sim`, e como isso se verifica?\"
> Público: Arquitetura, `wyd-core` e `wyd-sim`
> Dono: equipe do `wyd-core` (com aprovação de arquitetura e `wyd-sim`)
> Base: `deprecated/docs/arquitetura/adr/0004-ecs-manual-diferido.md`, `0016-ia-npc-deterministica.md`, `0029-core-consome-matematica-de-wyd-sim.md`; `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §4, §6 (Q-1, Q-7); `planejamento-0.1.0/wyd-core/docs/planos/duplicacao-da-formula-de-dano.md`
> Revisado em: 2026-12-05

**Estado:** proposto (2026-12-07) — aceito em 2026-12-06; sem implementação concluída (issue #407 aberta) — **adota** as decisões do `deprecated` (`0004`, `0016`, `0029`, nível 4, `H`), aprovadas pelo dono em 2026-12-06; o `P0-1` (opção A) já foi executado em 2026-12-05.
**Implementação:** [#407](https://github.com/lucascantarelli/wyd/issues/407)

## Contexto

O `deprecated` decidiu **adiar o ECS manual**, manter **IA determinística** e fazer o **`core` consumir a
matemática do `wyd-sim`** (`H`: leitura dos ADRs `0004`, `0016`, `0029`). A `0.1.0` tem `entities`/`tick` e
`ai` em `wyd-core`, mas a fórmula de dano estava duplicada até 2026-12-05 (`P0-1`), e `skills`/`quests`
seguem sem dependência declarada do `wyd-sim` (Q-7, `V`).

Medição (`V`, 2026-12-05):

| Fato | Medição |
|---|---|
| ECS manual | `crates/wyd-core/src/{entities,tick}` (manual, não framework ECS) |
| IA determinística | `crates/wyd-core/src/ai`; 31 blocos de teste no crate |
| Duplicação de fórmula | **corrigida** em 2026-12-05 (`LCORE-05`, opção A) |
| `skills`/`quests` dependendo do `wyd-sim` | **ainda não** (Q-7) |

## Decisão

A `0.1.0` **propõe adotar o ECS manual diferido, a IA determinística e o consumo da matemática do `wyd-sim`
pelo `core`**: o `core` não reimplementa fórmula que o `sim` já tem; `skills`/`quests` passam a consumir o
`sim` como o combate passou a consumir em 2026-12-05.

## Consequências

- **Positivas:** fecha Q-1/Q-7; uma fonte por regra (AGENTS.md §5, item 5).
- **Negativas/custos:** exige dependência declarada e teste de mutação por módulo.
- **O que muda nos outros sistemas:** `wyd-sim` vira dependência de `wyd-core` para skills/quests; `wyd-server`
  consome o resultado. Nenhum contrato de fio muda.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| ECS framework agora | é o defeito que `0004` adiou (complexidade antes de necessidade) |
| IA não determinística | quebra replay e teste |
| Manter fórmula duplicada | é a regressão de `0029` (corrigida em 2026-12-05 para dano) |
| Manter como está e não registrar | deixa skills/quests com duas fontes |

## Como verificar

```bash
# 1. dependência core -> sim
grep -n 'wyd-sim' crates/wyd-core/Cargo.toml

# 2. funções de dano não duplicadas
grep -rn 'fn attack_power\|fn effective_defense\|fn damage_after_absorb\|fn damage_chain' crates/wyd-core/src crates/wyd-sim/src

# 3. skills/quests ainda sem consumo (prova do estado atual)
grep -rn 'wyd_sim' crates/wyd-core/src/skills crates/wyd-core/src/quests 2>/dev/null | head
```

A decisão entra em vigor quando `skills`/`quests` consumirem `wyd-sim` e o teste de mutação reprovar o `core`.

## Referências

- `deprecated/docs/arquitetura/adr/0004-ecs-manual-diferido.md`, `0016-ia-npc-deterministica.md`,
  `0029-core-consome-matematica-de-wyd-sim.md` (nível 4, `H`).
- `planejamento-0.1.0/wyd-core/docs/planos/duplicacao-da-formula-de-dano.md` (aceita, 2026-12-05).
- `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §4, §6 (Q-1, Q-7).
- `ADR-CORE-0001` (decisão C4); `ADR-SIM-0001` (aritmética em bps).
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1.
