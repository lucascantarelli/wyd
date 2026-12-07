# ADR-SRV-0002 — Autoridade server-side e versão de cliente no login (adoção de `0014`/`0020` do legado)

> Pergunta: \"por que a `0.1.0` não registra a autoridade server-side nem o gate de versão no login, e como isso se verifica?\"
> Público: Arquitetura, `wyd-server`, `wyd-net` e `wyd-portal`
> Dono: equipe do `wyd-server` (com aprovação de arquitetura)
> Base: `deprecated/docs/arquitetura/adr/0014-autoridade-server-side.md`, `0020-versao-de-cliente-no-login.md`; `planejamento-0.1.0/wyd-server/wyd-server-0.1.0.md`; `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §4, §9
> Revisado em: 2026-12-05

**Estado:** proposto (2026-12-07) — aceito em 2026-12-06; sem implementação concluída (issue #401 aberta) — **adota** as decisões do `deprecated` (`0014`, `0020`, nível 4, `H`), aprovadas pelo dono em 2026-12-06.
**Implementação:** [#401](https://github.com/lucascantarelli/wyd/issues/401)

## Contexto

O `deprecated` decidiu que **todo estado de jogo é autoridade do servidor** e que o **cliente tem versão
validada no login** (`H`: leitura dos ADRs `0014` e `0020`). A `0.1.0` tem contratos parciais em
`wyd-net`/`wyd-server`, mas **nenhum ADR** e **nenhum gate de versão no login** (`EPROD` ausente) (`V`,
2026-12-05). O OpenWYD reforça a regra de dono único do estado de mundo (OW-1), hoje prática, não decisão.

Medição (`V`, 2026-12-05):

| Fato | Medição |
|---|---|
| ADR de autoridade server-side na `0.1.0` | **nenhum** |
| Gate de versão no login | **ausente** (`EPROD` não existe) |
| `client_build` no manifesto | existe (`crates/wyd-launcher`) |
| Prova de fio (handshake) | **nenhuma** (`LPRT-03`/`LPRT-06` bloqueados) |

## Decisão

A `0.1.0` **propõe adotar a autoridade server-side com gate de versão no login**: nenhuma mutação de
estado de jogo é aceita do cliente sem validação de versão e de autoridade no servidor; cliente com versão
incompatível é recusado no login.

## Consequências

- **Positivas:** fecha a lacuna de autoridade (P0 de economia do legado); evita cliente antigo
  corrompendo estado.
- **Negativas/custos:** exige contrato de login e teste de recusa antes de código; depende de captura
  do cliente 7662 para provar fio.
- **O que muda nos outros sistemas:** `wyd-net` expõe a validação; `wyd-portal` não escreve estado vivo;
  `wyd-client` carrega versão do manifesto. Nenhum contrato de fio muda até haver captura.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Autoridade parcial (servidor valida só economia) | deixa combate/inventário expostos, como no legado antes de `0014` |
| Gate de versão no launcher, não no login | não protege contra cliente modificado que pula o launcher |
| Manter como está e não registrar | deixa a autoridade sem dono e sem prova |

## Como verificar

```bash
# 1. estado atual: sem gate de versão no login
grep -rn 'client_build\|client_version\|EPROD' crates/wyd-server/src --include='*.rs' | head

# 2. lacunas relacionadas
grep -n 'autoridade\|versão.*login\|EPROD' planejamento-0.1.0/wyd-server/lacunas.md | head
```

A decisão entra em vigor quando existir rota de login que recuse versão incompatível, com teste.

## Referências

- `deprecated/docs/arquitetura/adr/0014-autoridade-server-side.md`, `0020-versao-de-cliente-no-login.md` (nível 4, `H`).
- OpenWYD OW-1 (dono único do estado de mundo) — candidato relacionado, não coberto por esta ADR.
- `planejamento-0.1.0/wyd-server/wyd-server-0.1.0.md`; `LPRT-03`/`LPRT-06` (bloqueados como prova).
- `ADR-SRV-0001` (captura S7).
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1.
