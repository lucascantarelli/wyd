> Pergunta: "em que estado está o `wyd-server` hoje e o que falta para o processo de canal fechar a fase `R0`?"
> Público: desenvolvimento, arquitetura e QA do `wyd-server`
> Dono: equipe do `wyd-server`
> Base: [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md); [`esqueleto-de-ponta-a-ponta.md`](docs/planos/esqueleto-de-ponta-a-ponta.md); [`metricas.md`](docs/planos/metricas.md); [`lacunas.md`](lacunas.md); `crates/wyd-server/`
> Revisado em: 2026-12-14

**Estado:** execução. As fatias `F1`–`F3` foram entregues em **2026-12-04**: `/health`, `/ready`,
`/serv00.htm`, sonda UDP, `POST /internal/v1/control` (kick/broadcast com token, ack e auditoria), o
ECAP e o peer de A1. A reorganização em camadas é **proposta** de 2026-12-14; as fases `R0`–`R7` abrem
com o aceite do dono.

## 1. Escopo

Composição do processo e dos canais: login, controle, entrega e adaptadores HTTP/CPSock/Postgres. O
`wyd-server` compõe `wyd-net`, `wyd-core` e `wyd-db`; não decide regra de jogo, não calcula fórmula e
não fala com o navegador.

## 2. O que existe

As medições de módulo, teste e canal estão na §2 do
[`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) e na
[`metricas.md`](docs/planos/metricas.md) (`V`, 2026-12-04). Esta página não repete número.

## 3. O que falta

- **Aceite do plano**: o dono marca a linha do `wyd-server` na §1 do `checklist-aceite-donos.md`; a
  fase `R0` abre depois disso.
- **Passo 0 / `EPROD`**: não tem issue aberta, e o plano não o nomeia como fatia (`B4` de
  `wyd-ops/docs/planos/planejamento-do-projeto.md`). Precisa de issue com DoD e de página aceita antes
  do código.
- **Handshake de fio** (`LPRT-03`/`LPRT-06`): o cenário de fio fica em `H` até a captura.

## 4. Páginas do sistema

| Página | O que guarda |
|---|---|
| [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) | fonte: camadas, fases `R0`–`R7` e critério de saída |
| [`esqueleto-de-ponta-a-ponta.md`](docs/planos/esqueleto-de-ponta-a-ponta.md) | qual fatia prova qual canal |
| [`metricas.md`](docs/planos/metricas.md) | medição do planejamento e do crate |
| [`plano-de-testes.md`](docs/planos/plano-de-testes.md) | alvos e o que cada teste prova |
| [`endpoint-de-captura.md`](docs/specs/endpoint-de-captura.md) | contrato do ECAP |
| [`requisitos.md`](docs/specs/requisitos.md) | requisitos `RF-SRV` e `RNF-SRV` |
| [`lacunas.md`](lacunas.md) | registro de lacuna e decisão |
| [`proposta-decisoes-server.md`](docs/proposta-decisoes-server.md) | registro das decisões `Q-SRV-*` |

## 5. Como verificar

```bash
cargo nextest run -p wyd-server --tests
curl -s localhost:8080/health          # processo no Compose
make doc-build                          # link e âncora do site
```

O registro do que saiu desta árvore em 2026-12-14 está em
[`LIMPEZA-2026-12-14.md`](../LIMPEZA-2026-12-14.md) §8.15.
