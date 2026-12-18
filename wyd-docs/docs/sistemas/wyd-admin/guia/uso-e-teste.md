> Pergunta: "como executo o `wyd-admin` hoje, como chamo uma rota e como provo cada uma?"
> Público: Desenvolvedor do `wyd-admin`, QA e revisor
> Dono: equipe do wyd-admin

**Estado:** proposto. O crate já tem pool, transação, autenticação de serviço, idempotência, as oito ações do contrato — moderação, carteira, canal, imposto, preço, kick, broadcast e custódia — e o log estruturado sem PII (ADM-09).

## 1. Rodar o processo hoje

```bash
# Material de dev do mTLS (ADR-OPS-0022): gera .certs/{ca,server,client}.{crt,key}
wyd-ops/scripts/ca/gerar.sh
WYD_DB_URL_ADMIN='postgres://wyd_admin:test@127.0.0.1:5432/wyd' \
  WYD_SERVER_CONTROL_URLS='1:1=https://127.0.0.1:7111/internal/v1/control' \
  WYD_SERVER_CONTROL_TOKEN='segredo-do-elo' \
  WYD_SERVER_CONTROL_TLS_CA='.certs/ca.crt' \
  WYD_SERVER_CONTROL_TLS_CLIENT_CERT='.certs/client.crt' \
  WYD_SERVER_CONTROL_TLS_CLIENT_KEY='.certs/client.key' \
  cargo run --manifest-path crates/wyd-admin/Cargo.toml            # sobe em 127.0.0.1:7600
WYD_DB_URL_ADMIN='postgres://wyd_admin:test@127.0.0.1:5432/wyd' \
  WYD_GATEWAY_BIND=127.0.0.1:7610 cargo run --manifest-path crates/wyd-admin/Cargo.toml
cargo run --manifest-path crates/wyd-admin/Cargo.toml -- --health  # sonda e sai com 0/1
```

Não existe `Cargo.toml` de workspace na raiz: por isso todo comando usa `--manifest-path` (ou é rodado
dentro de `crates/wyd-admin/`).

```bash
curl -s http://127.0.0.1:7600/health   # {"status":"ok"}
curl -s http://127.0.0.1:7600/ready    # {"pronto":true}
curl -s http://127.0.0.1:7600/acoes    # 404 {"erro":"rota"}
```

Sem `WYD_DB_URL_ADMIN` o processo recusa subir e nomeia a variável. Com o pool aberto no papel `wyd_admin`,
`/health` não toca o banco e `/ready` faz um `SELECT` real, respondendo `200` ou `503 ADM_DB_UNAVAILABLE`.
As rotas atendidas hoje são `GET /actions/{key}`, `POST /accounts/{id}/moderation`,
`POST /accounts/{id}/wallet-adjustments`, `PUT /channels/{group_id}/{channel}`,
`PUT /cities/{code}/tax`, `PUT /items/{item_index}/prices/{npc_id}`,
`POST /sessions/{id}/kick`, `POST /broadcasts`, `POST /characters/{id}/escrow` e
`POST /escrows/{id}/{deliver|return|cancel}`. O `--health` é a sonda do `HEALTHCHECK` do container e
não depende de `curl` na imagem.

Cada ação reconhecida emite uma linha JSON no `stdout` com `event`, `service`, `trace_id`, `action`,
`route`, `outcome`, `status` e `audit_id`; corpo, nota, mensagem e token não entram no evento. `/health`
e `/ready` não geram linha. A nota do kick é validada, mas não é persistida nem registrada.

O kick e o broadcast precisam do elo com o `wyd-server`: `WYD_SERVER_CONTROL_URLS` mapeia
`grupo:canal` para o endpoint completo de controle (`https://`) e `WYD_SERVER_CONTROL_TOKEN` é o segredo
desse elo. O transporte é **mTLS TLS 1.3 obrigatório** (`ADR-OPS-0022`): o admin apresenta
`WYD_SERVER_CONTROL_TLS_CLIENT_CERT`/`_CLIENT_KEY` e confia em `WYD_SERVER_CONTROL_TLS_CA`; URL `http://`,
URL malformada ou material TLS ausente/inválido é fatal na subida. Sem destinos configurados, as duas
rotas respondem `503 ADM_SERVER_UNAVAILABLE` sem escrita; handshake recusado também vira `503` sem
escrita. O consumo no CPSock (`kick`/`broadcast`) existe desde 2026-12-17, o passo 6 do `wyd-server`
consome o deslocamento puro do `wyd-sim` (`LSIM-09`) desde o mesmo dia e o próximo item da fila do
servidor, catálogo de mapas/cena jogável, está bloqueado por fonte/curadoria (`wyd-server/lacunas.md`
§19); `economy/repasse` foi decidido em 2026-12-17 pela opção A e fica fora do `wyd-server` (não há
fluxo de economia definido no planejamento do servidor). O teste unitário do cliente sobe um servidor
TLS local com CA efêmera (`rcgen`) e prova corpo, `Authorization`, identidade de cliente e soma de
`delivered_to`.

No Compose de desenvolvimento o `gateway` recebe
`WYD_SERVER_CONTROL_URLS=1:1=https://server-canal-1:7111/internal/v1/control,1:2=https://server-canal-2:7112/internal/v1/control`,
o token local e os caminhos `/run/wyd/certs/{ca.crt,client.crt,client.key}` montados read-only de
`.certs/` (gerado por `wyd-ops/scripts/ca/gerar.sh`; `ca.key` não é montada). O listener TLS do controle
vive em `crates/wyd-server/src/adaptador/entrada/http/controle_tls.rs` (bind `7111`/`7112`; sondas
seguem HTTP em `7101`/`7102`) e o CPSock consome a fila enquanto o listener está no ar (ver
[`wyd-server` — visão geral](../../wyd-server/index.md)).

## 2. Chamar uma rota

Toda chamada leva os cabeçalhos de [contrato C4](../arquitetura/contrato-c4.md) §1: `Authorization: Bearer`
com o token de serviço, `X-Trace-Id`, o ator (`X-Staff-Person-Id` ou `X-Actor-Account-Id`) e, em `POST`/`PUT`,
`Idempotency-Key`.

Repetir com a mesma chave e o mesmo corpo devolve o resultado gravado; corpo diferente é `409
ADM_IDEMPOTENCY_KEY_REUSED`. A sequência transacional (chave, escrita, auditoria, `COMMIT`) está em
`acoes.md` §Regra comum.

Timeout não é sucesso: o estado é incerto e se reconcilia por `GET /actions/{key}` com a **mesma** chave,
nunca com chave nova. Os prazos são 5 s portal → admin, 2 s por transação e 1,5 s admin → `wyd-server`
(C4 §6).

## 3. Testar

```bash
cargo test --manifest-path crates/wyd-admin/Cargo.toml --all-targets
cargo test --manifest-path crates/wyd-admin/Cargo.toml --features pg --test sistema -- --test-threads=1
cargo llvm-cov --manifest-path crates/wyd-admin/Cargo.toml --features pg --all-targets --fail-under-lines 85
```

| Alvo | O que prova | Estado |
|---|---|---|
| unitários da lib | sonda, autenticação, validação, idempotência, log e cliente de controle | testes, dos quais 12 em `http`, `V` |
| `tests/contrato.rs` | envelope e status de cada rota | planejado |
| `tests/sistema/integracao_pg.rs` | escrita, auditoria, rollback, replay e concorrência de conta e carteira | implementado; cenários em PostgreSQL 17 |
| `tests/acoes.rs` | escrita, ledger, auditoria e rollback por ação | planejado |
| `tests/idempotencia.rs` | replay, conflito e duas requisições simultâneas | planejado |
| `tests/sistema/custodia.rs` | item em um lugar só, mochila cheia sem perda, estado inválido |; cenários no assunto `custodia` |
| `tests/sistema/canais.rs` | canal 0/faixa inválida, `404`, atualização com auditoria, replay e nenhum `INSERT` |; cenários no assunto `canais` |
| `tests/sistema/economia.rs` | imposto/preço com auditoria, faixa e `404`/`409`, replay, concorrência e rollback sem `INSERT` |; cenários no assunto `economia` |
| `tests/sistema/kick_broadcast.rs` | sem ack/timeout sem escrita, `200` com liberação e auditoria, `404`/`409`, broadcast sem tabela de jogo, replay e concorrência |; cenários no assunto `kick_broadcast`, com dublê do `wyd-server` |
| `tests/sistema/auditoria.rs` | `audit_id` ↔ linha de `ops.audit_log` ↔ replay sem duplicar, erro sem escrita e concorrência |; cenários no assunto `auditoria` |
| `tests/papel.rs` | `401`/`403` e `GRANT` real do papel | coberto por `integracao_pg` e `src/contrato/auth.rs`; arquivo separado não existe |

Regras de isolamento do `plano-de-testes.md`: banco efêmero por teste, fixture por factory (sem id mágico),
barreira de transação em vez de `sleep`, nenhum estado global e nenhum `SKIP` silencioso. Cobertura de
linha não substitui os seis comportamentos que o plano lista (sem escrita sem validação, sem duplicação,
sem escrita parcial, papel errado, concorrência, timeout).

## 4. Ordem para implementar uma rota

1. Confirmar a seção da rota no C4 e a seção correspondente de `acoes.md`; se a forma mudou, o dono é o C4.
2. Escrever primeiro o teste de contrato (status, envelope, cabeçalho ausente e papel) e o de ação
   (escrita, auditoria, rollback).
3. Implementar a validação antes do banco: nenhuma transação abre com corpo inválido.
4. Fechar a transação com a chave de idempotência e a auditoria no mesmo `COMMIT`.
5. Rodar `cargo test --manifest-path crates/wyd-admin/Cargo.toml --all-targets` e `make doc-build`;
   falha não é mascarada por filtro, `--no-fail-fast` ou `|| true`.

O checklist de componentes (quem chama quem, o que não pode violar) está em
[componentes](../arquitetura/componentes.md), e o efeito por tabela em `acoes.md` §1–§8.

## 5. O que ainda não dá para fazer

- **Kick e broadcast contra um processo real do `wyd-server`:** o endpoint `POST /internal/v1/control`
  existe e responde `200` com `delivered_to`; o consumo pelo CPSock entrou em 2026-12-17 (`lacunas.md`
  §18): `broadcast` entrega `MessagePanel` em CP1252 no escopo do processo e `kick` encerra a sessão alvo
  com release `Admin`. O elo do admin segue provado com dublê/servidor local e o consumo tem testes de fio
  no CPSock em memória; falta apenas a prova ponta a ponta com processo real + PostgreSQL + cliente
  `WYD.exe` (operador/ambiente) e o gateway dev sem `503`.
- **Coleta do log por um agregador:** o evento sai no `stdout`; o envio para um coletor externo é
  operação do `wyd-ops` e ainda não tem destino configurado. A cobertura, ao contrário, já é medida no
  CI pelo job `coverage-admin`.
