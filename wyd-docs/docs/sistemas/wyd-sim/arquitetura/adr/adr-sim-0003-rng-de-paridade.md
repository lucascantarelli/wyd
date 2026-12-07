# ADR-SIM-0003 — RNG de paridade (adoção de OW-2)

> Pergunta: \"por que a `0.1.0` adota RNG de paridade no `wyd-sim`, e como isso se verifica?\"
> Público: Arquitetura, `wyd-sim` e `wyd-core`
> Dono: equipe do `wyd-sim` (com aprovação de arquitetura)
> Base: OpenWYD OW-2; `deprecated/docs/arquitetura/adr/0016-ia-npc-deterministica.md`; `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §5, §9 (D-4); `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`
> Revisado em: 2026-12-05

**Estado:** proposto (2026-12-07) — aceito em 2026-12-06; sem implementação concluída (issue #411 aberta) — **adota** o candidato OW-2 do OpenWYD, aprovado pelo dono em 2026-12-06.
**Implementação:** [#411](https://github.com/lucascantarelli/wyd/issues/411)

## Contexto

O OpenWYD fixa que o **RNG é de paridade** (OW-2, `H`: leitura do `CLAUDE.md` do OpenWYD), para que o
servidor e o cliente 7662 concordem em replay. A `0.1.0` tem `wyd-sim` com aritmética inteira em bps
(`ADR-SIM-0001`), mas **sem política de RNG registrada**; `LPRT-03`/`LPRT-06` seguem bloqueados como prova
(`V`, 2026-12-05).

Medição (`V`, 2026-12-05):

| Fato | Medição |
|---|---|
| Aritmética inteira em bps | `crates/wyd-sim` (ADR-SIM-0001 aceito) |
| Política de RNG | **não registrada** |
| ADR de RNG na `0.1.0` | **nenhum** |
| Prova de fio (handshake) | **nenhuma** (`LPRT-03`/`LPRT-06` bloqueados) |

## Decisão

A `0.1.0` **propõe adotar RNG de paridade no `wyd-sim`**: a mesma semente/sequência usada pelo servidor é
reproduzível pelo cliente 7662 em replay, sem RNG não determinístico no hot path.

## Consequências

- **Positivas:** fecha a lacuna de replay (D-4); evita divergência servidor/cliente.
- **Negativas/custos:** exige captura do cliente 7662 para provar a sequência.
- **O que muda nos outros sistemas:** `wyd-core` consome o RNG do `sim`; `wyd-server` não gera RNG próprio.
  Nenhum contrato de fio muda até haver captura.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| RNG por nó sem paridade | quebra replay |
| RNG no `core` | duplica fonte (Q-1) |
| Manter como está e não registrar | deixa a paridade sem dono |

## Como verificar

```bash
# 1. rng no sim (prova do estado atual)
grep -rn 'rng\|Rng\|rand' crates/wyd-sim/src | head

# 2. nenhum ADR de RNG existe hoje (prova do estado atual)
grep -rn 'rng\|Rng' wyd-docs/docs/sistemas/wyd-sim/arquitetura/adr --include='*.md' | grep -v 'adr-sim-0003'   # sem saída relevante

# 3. lacunas relacionadas
grep -n 'LPRT-03\|LPRT-06\|rng\|paridade' planejamento-0.1.0/wyd-sim/lacunas.md 2>/dev/null | head
```

A decisão entra em vigor quando existir ADR aceito e captura do cliente 7662 provando a sequência.

## Referências

- OpenWYD OW-2 (RNG de paridade).
- `deprecated/docs/arquitetura/adr/0016-ia-npc-deterministica.md` (nível 4, `H`).
- `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §5, §9 (D-4).
- `ADR-SIM-0001` (aritmética em bps); `ADR-CORE-0003` (IA determinística).
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1.
