# ADR-OPS-0015 — mTLS/gRPC no link interno (candidato OW-5)

> Pergunta: \"por que a `0.1.0` mantém HTTP interno com token em vez de mTLS/gRPC no link interno, e como isso se verifica?\"
> Público: Arquitetura, `wyd-ops` e `wyd-admin`
> Dono: equipe do `wyd-ops` (com aprovação de arquitetura e `wyd-admin`)
> Base: OpenWYD OW-5; `deprecated/docs/arquitetura/adr/0014-autoridade-server-side.md`; `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §5, §9 (D-7); `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-06), **superado no mesmo dia por `ADR-OPS-0019`** — **registra** o candidato OW-5 do OpenWYD como opção e decide **manter HTTP interno com token**; o `ADR-OPS-0019` remove o gRPC e adota codec binário custom no link interno. O estado do censo é `aceito` (decisão tomada); a vigência é `superado` (ver abaixo).
**Implementação:** [#413](https://github.com/lucascantarelli/wyd/issues/413) — fechada como `not planned` em 2026-12-06T20:25:23Z para registrar a superação.

**Aceito e superado não são rótulos alternativos.** A decisão foi tomada e aprovada pelo dono em
2026-12-06 (por isso o aceite está registrado); no mesmo dia o `ADR-OPS-0019` a substituiu (por isso o
estado vigente é `superado`). Quem conta para vigência é `superado`: esta página fica como registro
histórico do candidato OW-5, e o substituto é quem governa — hoje `proposto` porque a implementação
([#415](https://github.com/lucascantarelli/wyd/issues/415)) segue aberta.

## Contexto

O OpenWYD usa **mTLS/gRPC no link interno** (OW-5, `H`: leitura do `CLAUDE.md` do OpenWYD). A
`0.1.0` usa **HTTP interno com token** (`ADR-ADM-0001`), com `POST /internal/v1/control` e ack/
auditoria (`V`, 2026-12-05). A topologia interna não está decidida; o review completo marca a
divergência como candidata, não decisão (`AGENTS.md` §5, item 8).

Medição (`V`, 2026-12-05):

| Fato | Medição |
|---|---|
| Link interno atual | HTTP com token (`ADR-ADM-0001`) |
| mTLS/gRPC | **não implementado** |
| ADR de topologia interna na `0.1.0` | **nenhum** |
| Risco | divergência de topologia não decidida |

## Decisão

A `0.1.0` **propõe manter HTTP interno com token** como decisão vigente e registrar a topologia
interna como ADR proposto, sem migrar para mTLS/gRPC enquanto não houver necessidade medida
(latência, segurança ou contrato de serviço).

## Consequências

- **Positivas:** fecha a lacuna de topologia sem forçar migração; mantém o contrato atual.
- **Negativas/custos:** exige medição de latência/segurança antes de qualquer migração.
- **O que muda nos outros sistemas:** `wyd-admin` continua com o canal de controle atual. Nenhum
  contrato de fio muda até haver medição.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Migrar para mTLS/gRPC agora | custo sem necessidade medida |
| Manter sem registrar | deixa a topologia sem dono |
| Proibir mTLS/gRPC para sempre | fecha opção sem medição |

## Como verificar

```bash
# 1. canal de controle atual
grep -rn 'internal/v1/control\|control.*token' crates/wyd-admin/src crates/wyd-server/src | head

# 2. nenhum ADR de topologia interna existe hoje (prova do estado atual)
grep -rn 'mTLS\|gRPC\|topologia interna' wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr --include='*.md' | grep -v 'adr-ops-0015'   # sem saída relevante

# 3. lacuna correspondente
grep -rn 'OW-5\|mTLS\|gRPC' planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md | head
```

Esta decisão **não** entra em vigor: foi superada pelo `ADR-OPS-0019` no mesmo dia. A verificação
útil é a do substituto; aqui resta a prova de que o gRPC não foi adotado.

## Referências

- OpenWYD OW-5 (mTLS/gRPC no link interno).
- `deprecated/docs/arquitetura/adr/0014-autoridade-server-side.md` (nível 4, `H`).
- `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §5, §9 (D-7).
- `ADR-ADM-0001` (canal de controle HTTP síncrono com ack).
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1.
