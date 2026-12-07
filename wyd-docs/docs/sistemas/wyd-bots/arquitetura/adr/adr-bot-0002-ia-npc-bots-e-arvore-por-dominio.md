# ADR-BOT-0002 — IA de NPC/bots e árvore por domínio (adoção de `0010`/`0027`)

> Pergunta: \"por que a `0.1.0` mantém IA de NPC/bots e a árvore por domínio no `wyd-bots`, e como isso se verifica?\"
> Público: Arquitetura, `wyd-bots` e `wyd-core`
> Dono: equipe do `wyd-bots` (com aprovação de arquitetura)
> Base: `deprecated/docs/arquitetura/adr/0010-ia-npc-bots.md`, `0027-arvore-por-dominio-no-wyd-bots.md`; `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §4; `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`
> Revisado em: 2026-12-05

**Estado:** proposto (2026-12-07) — aceito em 2026-12-06; sem implementação concluída (issue #409 aberta) — **adota** as decisões do `deprecated` (`0010`, `0027`, nível 4, `H`), aprovadas pelo dono em 2026-12-06.
**Implementação:** [#409](https://github.com/lucascantarelli/wyd/issues/409)

## Contexto

O `deprecated` decidiu que a **IA de NPC/bots** é diferida e que a **árvore do `wyd-bots` é por domínio**
(`H`: leitura dos ADRs `0010`, `0027`). A `0.1.0` tem `crates/wyd-bots` com `ai/`, `combat/`, `movement/`,
`spawn/`, mas **sem ADR** e sem link com a IA determinística do `core` (Q-7, `V`).

Medição (`V`, 2026-12-05):

| Fato | Medição |
|---|---|
| IA de NPC/bots | `crates/wyd-bots/src/coexistence_bot` |
| Árvore por domínio | `crates/wyd-bots/src/` |
| ADR de IA/bots/árvore na `0.1.0` | **nenhum** (só `ADR-BOT-0001`, CI efêmero) |
| Link com IA determinística do `core` | não registrado |

## Decisão

A `0.1.0` **propõe adotar a IA de NPC/bots diferida e a árvore por domínio no `wyd-bots`**, compartilhando
a regra de determinismo com o `core` (`ADR-CORE-0003`).

## Consequências

- **Positivas:** fecha a lacuna de IA/bots; uma fonte por regra de determinismo.
- **Negativas/custos:** exige teste que falhe com bot não determinístico.
- **O que muda nos outros sistemas:** `wyd-core` provê a regra; `wyd-server` consome o resultado. Nenhum
  contrato de fio muda.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| IA não determinística | quebra replay e teste |
| Árvore plana | perde coesão por domínio |
| Manter como está e não registrar | deixa a IA/bots sem dono |

## Como verificar

```bash
# 1. estrutura por domínio
ls crates/wyd-bots/src

# 2. nenhum ADR de IA/bots/árvore existe hoje (prova do estado atual)
grep -rn 'ia de npc\|árvore por domínio' wyd-docs/docs/sistemas/wyd-bots/arquitetura/adr --include='*.md' | grep -v 'adr-bot-0002'   # sem saída relevante

# 3. lacuna correspondente
grep -rn 'wyd-bots\|bot' planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md | head
```

A decisão entra em vigor quando existir ADR aceito e teste determinístico de bot.

## Referências

- `deprecated/docs/arquitetura/adr/0010-ia-npc-bots.md`, `0027-arvore-por-dominio-no-wyd-bots.md`
  (nível 4, `H`).
- `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §4.
- `ADR-BOT-0001` (CI efêmero); `ADR-CORE-0003` (IA determinística).
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1.
