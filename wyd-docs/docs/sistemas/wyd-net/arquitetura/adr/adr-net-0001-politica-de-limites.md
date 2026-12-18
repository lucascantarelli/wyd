# ADR-NET-0001 — Política de limites (Q-NET-1 = A)

> Pergunta: "qual política de limites o `wyd-net` adota e como verificá-la?"
> Público: Arquitetura e desenvolvimento
> Dono: `wyd-net`

**Estado:** aceito.

## Contexto

A decisão `Q-NET-1 = A` foi tomada (política de limites); o número concreto (`LNET-01`) foi medido em loopback no Compose em 2026-12-17 (`planejamento-0.1.0/wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2) e fechou a lacuna. Esta ADR registra a política; o valor numérico é a medição datada.

## Decisão

Adotar a política `Q-NET-1 = A` para limites por IP/sessão e backpressure, com a medição
`LNET-01` de 2026-12-17 definindo o envelope final antes de fixar em código: handshake 10,085 s, ociosidade 120,769 s, taxa sustentada de 492,9 req/s em 1 conexão e par de saturação (1 conexão saudável, 10 conexões no primeiro ponto de saturação) em uma origem única. A aplicação dos tetos e o teste de recusa por motivo foram feitos na `N3`, e a `N4` transportou a conexão pelo adaptador Tokio sem alterar esses valores.

## Consequências

- Positivas: fronteira clara para rate-limit e hardening (F2).
- Negativas: número final depende de medição real; não pode ser inventado. A medição de 2026-12-17 vale para a stack Compose em loopback com 1 vCPU e uma origem; a `N3` aplicou os tetos e a `N4` os transportou pelo adaptador Tokio (verificação na §4.6.4), sem mudar o perfil; re-medir quando o shard ou o ambiente mudar.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Fixar número sem medição | Viola evidência (`V`/`H`/`P`) |

## Como verificar

Medição `LNET-01` concluída e registrada em `medicoes-lnet-01-lbot-03.md` §4.6.2, `lacunas.md` e `docs/proposta-decisoes-net.md` (2026-12-17), com aplicação na `N3` e verificação pós-`N4` na §4.6.3/§4.6.4.

## Referências

- Lacuna: `LNET-01` (fechada pela medição em 2026-12-17).
