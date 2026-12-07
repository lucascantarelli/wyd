# ADR-CORE-0002 — Inventário autoritativo e regra de gema (adoção das decisões `0012`/`0015` do legado)

> Pergunta: \"por que a `0.1.0` ainda não tem inventário autoritativo nem regra de gema, e o que falta para isso?\"
> Público: Arquitetura, `wyd-core` e `wyd-sim`
> Dono: equipe do `wyd-core` (com aprovação de arquitetura)
> Base: `deprecated/docs/arquitetura/adr/0012-gema-no-inventario.md`, `0015-inventario-autoritativo.md`; `planejamento-0.1.0/wyd-docs/docs/planos/mapa-de-gaps.md` §2; `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`
> Revisado em: 2026-12-05

**Estado:** proposto (2026-12-07) — aceito em 2026-12-06; sem implementação concluída (issue #400 aberta) — **adota** as decisões do `deprecated` (`0012`, `0015`, nível 4, `H`), aprovadas pelo dono em 2026-12-06.
**Implementação:** [#400](https://github.com/lucascantarelli/wyd/issues/400)

## Contexto

O `deprecated` decidiu que o **inventário é autoritativo** e que a **gema ocupa slot no inventário**
(`H`: leitura dos ADRs `0012` e `0015`). A `0.1.0` **não** registrou equivalente: `wyd-core` não tem
módulo de inventário e nenhuma regra de gema aparece em `crates/*/src` (`V`, 2026-12-05).

Medição (`V`, 2026-12-05):

| Fato | Medição |
|---|---|
| Módulo de inventário em `wyd-core` | **ausente** (`mapa-de-gaps.md` §2) |
| Ocorrência de regra de gema | **nenhuma** em `crates/*/src` |
| ADR de inventário na `0.1.0` | **nenhum** |

## Decisão

A `0.1.0` **propõe adotar o inventário autoritativo com slot de gema**: todo item (incluindo gema)
vive no inventário do servidor, e a mutação de slot é operação autoritativa, nunca do cliente.

## Consequências

- **Positivas:** fecha a lacuna de autoridade de inventário (P0 de economia do legado); alinha com
  `ADR-0014` (autoridade server-side).
- **Negativas/custos:** exige módulo novo em `wyd-core` e testes de slot/concorrência antes de código.
- **O que muda nos outros sistemas:** `wyd-server` passa a depender de contrato de inventário do `wyd-core`;
  `wyd-portal` só lê, nunca escreve. Nenhum contrato de fio muda até haver captura.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Inventário no cliente, servidor valida depois | é o defeito que `0015` fechou no legado |
| Gema fora do inventário (slot separado) | é o defeito que `0012` fechou no legado |
| Manter como está e não registrar | deixa a autoridade sem dono |

## Como verificar

```bash
# 1. estado atual: sem inventário nem gema
find crates/wyd-core/src -iname '*invent*' -o -iname '*gem*' 2>/dev/null | grep -v target || echo "sem módulo"
grep -rn 'gema\|gem_slot\|inventory' crates/wyd-core/src --include='*.rs' | head

# 2. lacuna correspondente
grep -n 'inventário\|gema' planejamento-0.1.0/wyd-core/lacunas.md | head
```

A decisão entra em vigor quando existir módulo de inventário em `wyd-core` com teste de slot de gema.

## Referências

- `deprecated/docs/arquitetura/adr/0012-gema-no-inventario.md`, `0015-inventario-autoritativo.md` (nível 4, `H`).
- `planejamento-0.1.0/wyd-docs/docs/planos/mapa-de-gaps.md` §2.
- `ADR-CORE-0001` (decisão C4).
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1.
