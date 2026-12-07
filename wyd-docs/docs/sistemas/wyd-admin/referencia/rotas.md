> Pergunta: "quais rotas o `wyd-admin` expõe, com que ator, qual efeito e qual ação de auditoria?"
> Público: Desenvolvedor do `wyd-admin` e do BFF do portal
> Dono: equipe do wyd-admin
> Base: [contrato C4](../arquitetura/contrato-c4.md) §1–§6; `acoes.md` §Regra comum e §1–§8; `requisitos.md` `RN-ADM-001`
> Revisado em: 2026-12-01

**Estado:** proposto (2026-11-30; rotas medidas em 2026-12-01; log estruturado em 2026-12-01). As doze
rotas de ação são atendidas por `crates/wyd-admin/`, e cada ação reconhecida emite um evento JSON sem
PII. A tabela descreve o contrato e o efeito por rota; a forma exata continua no C4.

Esta página é a **consulta rápida** por rota. Ela não repete payload, status, códigos de erro nem prazos:
a forma exata tem um dono só, o [contrato C4](../arquitetura/contrato-c4.md) — §4 para as rotas, §3 para o
envelope de erro, §6 para os prazos. O efeito no banco e a sequência SQL são de
`planejamento-0.1.0/wyd-admin/docs/specs/acoes.md`.

## 1. Atores e cabeçalhos

| Grupo | Ator | Cabeçalho que identifica | Papel |
|---|---|---|---|
| Rotas 1–7 | staff | `X-Staff-Person-Id` | `moderator` ou `admin`, por rota |
| Rotas 8–11 | conta do jogador | `X-Actor-Account-Id` | titular da conta citada |
| Todas | serviço do portal | `Authorization: Bearer` + `X-Trace-Id` | token por ambiente, decidido em 2026-11-22 |

`Idempotency-Key` é obrigatória em `POST`/`PUT`; o escopo é `(chamador, método, rota-modelo, chave)` e a
retenção é de 7 dias. A descrição completa dos cabeçalhos e do token está em
[contrato C4](../arquitetura/contrato-c4.md) §1–§2 e em
[autenticação e controle](../arquitetura/autenticacao-e-controle.md).

## 2. Rotas de ação

| # | Método e rota | Ator | Efeito | Auditoria | Seção dona |
|---:|---|---|---|---|---|
| 1 | `POST /accounts/{account_id}/moderation` | staff `moderator` | upsert em `game.account_moderation` | `admin.account.moderate` | C4 §4.1 |
| 2 | `POST /accounts/{account_id}/wallet-adjustments` | staff `admin` | `account_wallet` + linha em `account_ledger` | `admin.wallet.adjust` | C4 §4.2 |
| 3 | `PUT /channels/{group_id}/{channel}` | staff `admin` | `UPDATE` em `game.server_channel` | `admin.channel.update` | C4 §4.3 |
| 4 | `POST /sessions/{session_id}/kick` | staff `moderator` | ack do `wyd-server`, depois `released_at` na sessão | `admin.session.kick` | C4 §4.4 |
| 5 | `POST /broadcasts` | staff `moderator` | envia ao `wyd-server`; nenhuma tabela de jogo | `admin.broadcast` | C4 §4.5 |
| 6 | `PUT /cities/{code}/tax` | staff `admin` | `UPDATE` em `game.city` | `admin.city.tax` | C4 §4.6 |
| 7 | `PUT /items/{item_index}/prices/{npc_id}` | staff `admin` | `UPDATE` em `game.item_price` | `admin.item.price` | C4 §4.7 |
| 8 | `POST /characters/{character_id}/escrow` | titular da conta | move `character_item` → `market_escrow` (`retido`) | `admin.escrow.hold` | C4 §4.9 |
| 9 | `POST /escrows/{escrow_id}/deliver` | titular da conta compradora | `character_item` no destino + `escrow` `entregue` | `admin.escrow.deliver` | C4 §4.10 |
| 10 | `POST /escrows/{escrow_id}/return` | titular da conta vendedora | item volta ao personagem de origem; `escrow` `devolvido` | `admin.escrow.return` | C4 §4.11 |
| 11 | `POST /escrows/{escrow_id}/cancel` | titular da conta vendedora | mesmo estado de `return`, com ação distinta | `admin.escrow.cancel` | C4 §4.12 |
| 12 | `POST /accounts` | serviço do portal (`X-Person-Id`) | cria `game.account` + `game.account_wallet` com `coin = 0` | `admin.account.create` | C4 §4.14 |

A rota 12 é de serviço: o portal autentica a pessoa e envia `X-Person-Id`; não aceita staff nem conta de
jogador como ator e nasce da decisão do `ADR-POR-0002` para o `RF-POR-004` (§4.13 do C4).

As rotas 4 e 5 exigem `WYD_SERVER_CONTROL_URLS`/`WYD_SERVER_CONTROL_TOKEN`; sem ack do processo do
canal não há escrita local. As rotas 8–11 não chamam o `wyd-server` e não aceitam staff:
`X-Staff-Person-Id` nelas é `403`. A invariante das quatro é que o item existe em **um** lugar só
(`character_item`, custódia `retido` ou já entregue) e as duas escritas acontecem na mesma transação.

## 3. Rotas utilitárias

| Rota | Resposta | Uso |
|---|---|---|
| `GET /health` | `200` com `{"status":"ok"}` | sonda de processo, sem banco |
| `GET /ready` | `200` quando banco e idempotência respondem; `503 ADM_DB_UNAVAILABLE` | prontidão para o `wyd-ops` |
| `GET /actions/{key}` | estado `completed`/`failed` e corpo gravado; `404` quando não há registro | reconciliação depois de timeout |

`GET /actions/{key}` só devolve estado fechado: `in_progress` não é commitado e não é observável por outra
sessão. A forma das três está em [contrato C4](../arquitetura/contrato-c4.md) §5.

## 4. O que toda rota de mutação promete

| Promessa | Onde está a regra |
|---|---|
| Uma transação por requisição, com auditoria dentro dela | `acoes.md` §Regra comum; `RN-ADM-003` |
| Replay seguro pela mesma chave; corpo diferente é `409` | C4 §2; `RF-ADM-008` |
| `expected_*` divergente não escreve nada | C4 §4; `RNF-ADM-005` (concorrência otimista) |
| Nenhuma escrita em `portal`; nenhum `DELETE` fora da custódia | C4 §4.8; `acoes.md` §O que nenhuma ação faz |
| Sem hash, token, segredo TOTP ou PII na resposta e no log | `RN-ADM-005` |
| Uma linha JSON por ação, com `trace_id`, ação, rota, resultado, status e `audit_id`; sem corpo nem nota | C4 §1; ADM-09 |
| Erro do admin não é compensado por escrita no portal | `RN-ADM-006` |

Esta tabela aponta os donos; não é a lista fechada de erros nem de campos. Para implementar uma rota, leia
a seção dela no C4 e a seção correspondente de `acoes.md` antes de escrever código.
