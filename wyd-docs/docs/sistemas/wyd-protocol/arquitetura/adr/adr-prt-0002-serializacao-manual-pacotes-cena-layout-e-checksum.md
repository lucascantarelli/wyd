# ADR-PRT-0002 — Serialização manual, pacotes de cena, layout por offset e política de checksum (adoção de `0005`/`0025` e OW-3/OW-4)

> Pergunta: \"por que a `0.1.0` mantém serialização manual, pacotes de cena no payload, layout por offset explícito e checksum não rejeitante, e como isso se verifica?\"
> Público: Arquitetura, `wyd-protocol` e `wyd-client`
> Dono: equipe do `wyd-protocol` (com aprovação de arquitetura)
> Base: `deprecated/docs/arquitetura/adr/0005-serializacao-manual-diferida.md`, `0025-pacotes-de-cena-no-payload.md`; OpenWYD OW-3, OW-4; `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §5, §9 (D-3); `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`
> Revisado em: 2026-12-05

**Estado:** proposto (2026-12-07) — aceito em 2026-12-06; sem implementação concluída (issue #408 aberta) — **adota** as decisões do `deprecated` (`0005`, `0025`, nível 4, `H`) e os candidatos OW-3/OW-4 do OpenWYD, aprovadas pelo dono em 2026-12-06.
**Implementação:** [#408](https://github.com/lucascantarelli/wyd/issues/408)

## Contexto

O `deprecated` decidiu **serialização manual diferida** e **pacotes de cena no payload** (`H`: leitura dos
ADRs `0005`, `0025`). O OpenWYD fixa **layout por offset explícito** e **checksum não rejeitante por
padrão** (OW-3, OW-4, `H`). A `0.1.0` tem `payload/*` com offsets explícitos e `codec/checksum.rs`, mas **sem
ADR** e **sem política de rejeição registrada**; `LPRT-03`/`LPRT-06` seguem bloqueados como prova (`V`,
2026-12-05).

Medição (`V`, 2026-12-05):

| Fato | Medição |
|---|---|
| Serialização manual | `crates/wyd-protocol/src/payload/*` com offsets explícitos |
| Pacotes de cena | `crates/wyd-protocol/src/payload/scene.rs` |
| Checksum | `codec/checksum.rs` existe; política de rejeição não registrada |
| ADR de serialização/layout/checksum na `0.1.0` | **nenhum** (só `ADR-PRT-0001`, build-alvo 7662) |
| Prova de fio | **nenhuma** (`LPRT-03`/`LPRT-06` bloqueados) |

## Decisão

A `0.1.0` **propõe adotar serialização manual, pacotes de cena no payload, layout por offset explícito e
checksum não rejeitante por padrão** (com override), preservando paridade com o cliente 7662.

## Consequências

- **Positivas:** fecha a lacuna de paridade de layout/checksum; evita rejeitar checksum quebrar o alvo 7662.
- **Negativas/custos:** exige captura do cliente 7662 para provar fio; define override de rejeição.
- **O que muda nos outros sistemas:** `wyd-client` consome o layout; `wyd-server` valida checksum sem rejeitar
  por padrão. Nenhum contrato de fio muda até haver captura.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Serialização automática (derive) | perde controle de offset e paridade byte a byte |
| Checksum rejeitante sempre | quebra o alvo 7662 (D-3) |
| Layout adivinhado | risco de duplicar item |
| Manter como está e não registrar | deixa a política sem dono |

## Como verificar

```bash
# 1. offsets e checksum existem
grep -rn 'offset' crates/wyd-protocol/src/payload/scene.rs | head
ls crates/wyd-protocol/src/codec/checksum.rs

# 2. nenhum ADR de serialização/layout/checksum existe hoje (prova do estado atual)
grep -rn 'serialização manual\|layout por offset\|checksum não rejeitante' wyd-docs/docs/sistemas/wyd-protocol/arquitetura/adr --include='*.md' | grep -v 'adr-prt-0002'   # sem saída relevante

# 3. lacunas relacionadas
grep -n 'LPRT-03\|LPRT-06\|checksum\|layout' planejamento-0.1.0/wyd-protocol/lacunas.md | head
```

A decisão entra em vigor quando existir ADR aceito e captura do cliente 7662 provando o layout/checksum.

## Referências

- `deprecated/docs/arquitetura/adr/0005-serializacao-manual-diferida.md`, `0025-pacotes-de-cena-no-payload.md`
  (nível 4, `H`).
- OpenWYD OW-3 (layout por offset), OW-4 (checksum não rejeitante).
- `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §5, §9 (D-3).
- `ADR-PRT-0001` (build-alvo 7662).
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1.
