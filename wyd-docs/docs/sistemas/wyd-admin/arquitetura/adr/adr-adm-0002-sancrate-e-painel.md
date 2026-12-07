# ADR-ADM-0002 — Sancrate e painel do jogador (adoção da decisão `0019` do legado)

> Pergunta: \"por que a `0.1.0` tem sanções parciais e nenhum painel do jogador, e como isso se verifica?\"
> Público: Arquitetura, `wyd-admin` e `wyd-portal`
> Dono: equipe do `wyd-admin` (com aprovação de arquitetura e `wyd-portal`)
> Base: `deprecated/docs/arquitetura/adr/0019-sancrate-e-painel-do-jogador.md`; `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §4; `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`
> Revisado em: 2026-12-05

**Estado:** proposto (2026-12-07) — aceito em 2026-12-06; sem implementação concluída (issue #403 aberta) — **adota** a decisão do `deprecated` (`0019`, nível 4, `H`), aprovada pelo dono em 2026-12-06.
**Implementação:** [#403](https://github.com/lucascantarelli/wyd/issues/403)

## Contexto

O `deprecated` decidiu o modelo de **sancrate e painel do jogador** (`H`: leitura do ADR `0019`). A `0.1.0`
tem sanções parciais (`crates/wyd-admin/src/acoes/economia.rs`) e **nenhum painel no portal** (`V`,
2026-12-05).

Medição (`V`, 2026-12-05):

| Fato | Medição |
|---|---|
| Ações de sanção no `wyd-admin` | parcial (`acoes/economia.rs`) |
| Painel do jogador no `wyd-portal` | **ausente** |
| ADR de sancrate/painel na `0.1.0` | **nenhum** |

## Decisão

A `0.1.0` **propõe adotar o modelo de sancrate com painel do jogador**: sanções são aplicadas pelo
`wyd-admin` (autoridade), e o `wyd-portal` expõe o painel de leitura (status, histórico) sem escrever
estado vivo.

## Consequências

- **Positivas:** fecha a lacuna de moderação/auditoria; alinha com `ADR-ADM-0001` (canal de controle).
- **Negativas/custos:** exige contrato de sanção e teste de painel antes de código.
- **O que muda nos outros sistemas:** `wyd-portal` passa a ler sanções, não a escrevê-las; `wyd-server`
  consome a sanção no login/fluxo. Nenhum contrato de fio muda até haver captura.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Painel só no `wyd-admin` | jogador não tem visibilidade, como no legado antes de `0019` |
| Portal escreve sanção direto | viola a autoridade server-side (`ADR-SRV-0002` proposto) |
| Manter como está e não registrar | deixa a moderação sem dono |

## Como verificar

```bash
# 1. estado atual: sanções parciais, painel ausente
grep -rn 'sanc\|sanction' crates/wyd-admin/src crates/wyd-portal/src 2>/dev/null | head
grep -rn 'painel\|panel' wyd-portal/src 2>/dev/null | head

# 2. lacuna correspondente
grep -rn 'sancrate\|painel' planejamento-0.1.0 --include='*.md' | head
```

A decisão entra em vigor quando existir painel de leitura no `wyd-portal` e teste de sanção no `wyd-admin`.

## Referências

- `deprecated/docs/arquitetura/adr/0019-sancrate-e-painel-do-jogador.md` (nível 4, `H`).
- `crates/wyd-admin/src/acoes/economia.rs`.
- `ADR-ADM-0001` (canal de controle HTTP síncrono com ack).
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1.
