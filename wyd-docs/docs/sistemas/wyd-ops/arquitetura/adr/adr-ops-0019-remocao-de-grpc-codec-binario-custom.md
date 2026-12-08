# ADR-OPS-0019 — Remoção de gRPC: codec binário custom em todo o link interno

> Pergunta: "o link interno entre sistemas usa gRPC/mTLS (ADR-OPS-0015) ou codec binário custom?"
> Público: Arquitetura e desenvolvimento
> Dono: `wyd-ops` (com aprovação do dono)
> Base: revisão de engenharia 2026-12-06; ADR-OPS-0015 (substituído); `wyd-protocol` (codec/opcodes)
> Revisado em: 2026-12-06

**Estado:** proposto (2026-12-07) — aceito em 2026-12-06; sem implementação concluída (issue #415 aberta) — substitui ADR-OPS-0015.
**Implementação:** [#415](https://github.com/lucascantarelli/wyd/issues/415)

## Contexto

ADR-OPS-0015 registrou o candidato OW-5 (gRPC + mTLS) e manteve HTTP interno com token. Na revisão de engenharia de 2026-12-06 o dono
decidiu **remover o gRPC** e usar um **codec binário custom** em todo o link interno (controle e
jogo de alta frequência), mantendo mTLS na camada de transporte.

Motivação (V, pesquisa 2026-12-06):
- gRPC (HTTP/2 + protobuf) tem ~167µs de latência mediana em IPC local vs ~4µs UDS.
- gRPC herda head-of-line blocking do TCP: pacote perdido bloqueia todos os streams.
- Padrão da indústria para MMORPG (MMOServer-Demo, open-mmorpg, vectorwake, Photon) é framing
  binário `[length][type][body]` sobre TCP/UDP, com AOI e delta compression.

## Decisão

O link interno usa **codec binário custom** com framing explícito (`[length][type][body]`), max-packet
guard e canais separados (reliable para input/ação, unreliable para posição), sobre transporte com
mTLS. `wyd-protocol` é dono do codec (opcodes/payloads gerados). gRPC é removido de todo o link
interno.

## Consequências

- **Positivas:** menor latência no hot path, sem head-of-line blocking, alinhado com `wyd-protocol`.
- **Negativas/custos:** perde tipagem/observabilidade do gRPC; exige implementação de framing,
  versionamento de protocolo e testes de stickiness/fragmentação.
- **O que muda nos outros sistemas:** `wyd-net`, `wyd-server`, `wyd-admin`, `wyd-portal` deixam de
  usar gRPC; mTLS permanece na camada de transporte.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Manter gRPC para tudo | overhead e HoL blocking em alta frequência |
| gRPC só para controle, custom para jogo | duas stacks de transporte; dono preferiu uma só |
| QUIC | complexidade adicional sem medição real |

## Como verificar

```bash
# framing presente no codec
grep -rn '\[length\]\|\[type\]\|\[body\]' wyd-docs/docs/sistemas/wyd-protocol 2>/dev/null | head
# nenhum uso de gRPC no link interno
grep -rn 'grpc\|tonic' crates/ 2>/dev/null | head
# mTLS no transporte do controle (medido em 2026-12-07: 0 listener TLS)
grep -rln 'TlsAcceptor\|ServerConfig' crates/*/src
```

O mTLS prometido na decisão é a fase proposta em `ADR-OPS-0022`
(`wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0022-mtls-no-transporte-do-controle.md`),
com a fatia `planejamento-0.1.0/wyd-ops/docs/planos/fatia-002-mtls-admin-server.md`; os dois greps de
TLS acima são a linha de base dela. Nada de mTLS está em vigor até essa proposta ser aceita.

## Referências

- ADR-OPS-0015 (substituído).
- `wyd-docs/docs/sistemas/wyd-protocol` (codec/opcodes).
- Review de engenharia 2026-12-06 §4.
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`.
