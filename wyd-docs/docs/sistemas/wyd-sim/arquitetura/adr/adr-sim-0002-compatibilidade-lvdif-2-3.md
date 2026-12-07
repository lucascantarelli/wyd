# ADR-SIM-0002 — Compatibilidade `lvdif` 2/3 (adoção da decisão `0031` do legado)

> Pergunta: \"a `0.1.0` suporta `lvdif` 2/3, e como isso se verifica?\"
> Público: Arquitetura, `wyd-sim` e `wyd-db`
> Dono: equipe do `wyd-sim` (com aprovação de arquitetura e `wyd-db`)
> Base: `deprecated/docs/arquitetura/adr/0031-compatibilidade-lvdif-2-3.md` (proposta no legado); `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §9 (D-4); `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`
> Revisado em: 2026-12-05

**Estado:** proposto (2026-12-07) — aceito em 2026-12-06; sem implementação concluída (issue #402 aberta) — **adota** a decisão do `deprecated` (`0031`, nível 4, `H`; era `proposta` também no legado), aprovada pelo dono em 2026-12-06.
**Implementação:** [#402](https://github.com/lucascantarelli/wyd/issues/402)

## Contexto

O `ADR-0031` do `deprecated` (proposta) tratou a **compatibilidade `lvdif` 2/3** como ruleset legado
isolado, com fallback para banda 1, recusando a leitura de memória adjacente (`H`: leitura do ADR do
legado). A `0.1.0` **não** tem nenhuma regra de `lvdif` no planejamento novo (`V`, 2026-12-05).

Medição (`V`, 2026-12-05):

| Fato | Medição |
|---|---|
| Regra de `lvdif` no planejamento novo | **nenhuma** ocorrência |
| Dono proposto no D-4 | `wyd-sim` + `wyd-db` |
| Alternativa recusada | leitura de memória adjacente (D-4, opção C) |

## Decisão

A `0.1.0` **propõe adotar o ruleset legado isolado com fallback para banda 1** para `lvdif` 2/3:
o código de compatibilidade fica isolado, não vaza para o caminho principal, e a banda 1 é o padrão.
Leitura de memória adjacente continua recusada.

## Consequências

- **Positivas:** evita regressão de paridade com o cliente 7662; mantém o caminho principal limpo.
- **Negativas/custos:** exige isolamento de módulo e teste de fallback antes de código.
- **O que muda nos outros sistemas:** `wyd-db` pode precisar de coluna/flag de versão; `wyd-server`
  consome o ruleset do `wyd-sim`. Nenhum contrato de fio muda até haver captura.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Fora de escopo | perde paridade com o cliente 7662 |
| Ler memória adjacente | recusado em D-4 (risco de corrupção) |
| Manter como está e não registrar | deixa a compatibilidade sem dono |

## Como verificar

```bash
# 1. estado atual: sem regra de lvdif
grep -rn 'lvdif' crates/ planejamento-0.1.0 --include='*.rs' --include='*.md' | grep -v 'adr-sim-0002'   # sem saída relevante

# 2. lacuna correspondente
grep -n 'lvdif\|LSIM' planejamento-0.1.0/wyd-sim/lacunas.md | head
```

A decisão entra em vigor quando existir módulo isolado em `wyd-sim` com teste de fallback para banda 1.

## Referências

- `deprecated/docs/arquitetura/adr/0031-compatibilidade-lvdif-2-3.md` (nível 4, `H`).
- `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §9 (D-4).
- `ADR-SIM-0001` (aritmética em bps).
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1.
- OpenWYD OW-2 (RNG de paridade) — candidato relacionado, não coberto por esta ADR.
