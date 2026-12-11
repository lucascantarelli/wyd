# ADR-OPS-0022 — mTLS no transporte do controle `admin → server`

> Pergunta: "o elo interno `wyd-admin` → `wyd-server` sobe sobre mTLS, e como isso se verifica?"
> Público: Arquitetura, `wyd-ops`, `wyd-admin` e `wyd-server`
> Dono: `wyd-ops` (com aprovação de `wyd-admin` e `wyd-server`)
> Base: `ADR-OPS-0019`; `ADR-ADM-0001`; `LAC-ADM-04`; `wyd-docs/docs/sistemas/wyd-admin/arquitetura/contrato-c4.md` §4.4/§4.5; `wyd-docs/docs/sistemas/wyd-admin/arquitetura/autenticacao-e-controle.md` §3; `ADR-OPS-0011`
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07) — decisão do dono, com uma divergência da recomendação: o mTLS é obrigatório desde a primeira entrega, **sem** a flag `WYD_SERVER_CONTROL_TLS=off` (pergunta 5). Nenhum código foi escrito ainda; a execução é a fatia `FATIA-002`.
**Implementação:** [#443](https://github.com/lucascantarelli/wyd/issues/443) — issue de execução da fatia; o aceite de 2026-12-07 está registrado nela.
**Fatia:** `planejamento-0.1.0/wyd-ops/docs/planos/fatia-002-mtls-admin-server.md` (aceita; fora do caminho wire-first `#416`).

## Contexto

O canal de controle é HTTP/JSON síncrono com ack (`ADR-ADM-0001`): o `wyd-admin` chama
`POST /internal/v1/control` no processo do canal, autentica com `Authorization: Bearer` e só grava
`released_at`/auditoria depois do `200 {"delivered_to":n}`. O `ADR-OPS-0019` decidiu o codec binário
custom no link interno "sobre transporte com mTLS" e registrou como consequência que "mTLS permanece na
camada de transporte". Essa parte não existe.

**Medição datada (2026-12-07, saída literal dos comandos):**

```bash
$ grep -rn 'tonic\|prost\|grpc' Cargo.toml crates/*/Cargo.toml | wc -l
0
$ grep -rln 'TlsAcceptor\|rustls\|ServerConfig' crates/*/src | wc -l
0
$ grep -rln 'rustls\|Tls' crates/wyd-admin/src crates/wyd-server/src | wc -l
0
$ grep -rn '\.pem\|certificad\|openssl\|rcgen' docker-compose*.yml wyd-ops/scripts | wc -l
0
$ grep -o 'http://server-canal[^,]*' docker-compose.dev.yml
http://server-canal-1:7101/internal/v1/control
http://server-canal-2:7102/internal/v1/control
$ grep -c '#\[test\]\|#\[tokio::test\]' crates/wyd-admin/tests/sistema/kick_broadcast.rs
12
```

O que a medição prova, item por item:

| Premissa | Comando (2026-12-07) | Resultado |
|---|---|---|
| gRPC removido do link interno | `grep -rn 'tonic\|prost\|grpc' Cargo.toml crates/*/Cargo.toml \| wc -l` | `0` |
| **nenhum** listener TLS em `crates/*/src` | `grep -rln 'TlsAcceptor\|rustls\|ServerConfig' crates/*/src \| wc -l` | `0` |
| admin/server não tocam TLS no código | `grep -rln 'rustls\|Tls' crates/wyd-admin/src crates/wyd-server/src \| wc -l` | `0` |
| **nenhum** material de certificado | `grep -rn '\.pem\|certificad\|openssl\|rcgen' docker-compose*.yml wyd-ops/scripts \| wc -l` | `0` |
| elo real é `http://` na porta das sondas | `grep -o 'http://server-canal[^,]*' docker-compose.dev.yml` | as duas URLs acima, sem `https` |
| cenários atuais do elo | `grep -c '#\[test\]\|#\[tokio::test\]' crates/wyd-admin/tests/sistema/kick_broadcast.rs` | `12` |

Estado das promessas:

- `ADR-OPS-0019`: promete mTLS no transporte e não tem critério que o meça — o "Como verificar" só
  procura `grpc`/`tonic`.
- `ADR-OPS-0015` (superado no mesmo dia): recusou migrar para mTLS "sem necessidade medida"; portanto
  nenhum ADR vigente **exige** a fase, e o `0019` não a detalha.
- `LAC-ADM-04`: no elo portal→admin escolheu token "sobre TLS" e **recusou** mTLS (PKI para um único
  chamador); o TLS prometido nessa frase também não existe (a medição acima encontra zero material).
- O controle usa `std::net::TcpListener` no mesmo listener das sondas (`/health`, `/ready`), o que
  torna sondas e controle inseparáveis hoje.

## Decisão (aceita em 2026-12-07)

O elo `wyd-admin` → `wyd-server` passa a exigir **mTLS no transporte desde a primeira entrega** — sem
flag de desligamento —, sem mudar o contrato HTTP/JSON:

1. O `wyd-server` sobe o controle em listener TLS 1.3 com **verificação obrigatória de certificado de
   cliente**; sem certificado válido não há HTTP, logo não há `401` — o handshake falha antes.
2. O `wyd-admin` apresenta certificado de cliente próprio e confia na CA interna; a URL do mapa
   `WYD_SERVER_CONTROL_URLS` passa a `https://`.
3. As sondas `/health` e `/ready` continuam **HTTP**, em bind separado (ou porta separada), para não
   exigir certificado de healthcheck de container.
4. O token de serviço `WYD_SERVER_CONTROL_TOKEN` **permanece** como autorização de aplicação: mTLS
   autentica o processo, o token autoriza o comando. Os `401`/`403` e a auditoria não mudam.
5. Rotação mínima: material lido no start; trocar certificado = reiniciar. Rotação a quente é uma das
   perguntas abertas (§"Perguntas abertas"), não parte desta proposta.
6. Fora de escopo: o fio do jogo (o cliente original CPSock não fala TLS), o elo portal→admin
   (`LAC-ADM-04` segue valendo) e o TLS do PostgreSQL.

O dono aprovou esta seção em 2026-12-07 com uma divergência explícita da recomendação: a pergunta 5
ficou em (a), mTLS já, e **não** na flag de desligamento. A issue #443 cita este ADR e conduz a
`FATIA-002`; o material de CA e os testes de handshake são pré-requisito da primeira entrega, não de
um passo posterior.

## Consequências

- **Positivas:** fecha a única promessa de transporte do `ADR-OPS-0019`; o token deixa de ser a única
  barreira se o link cruzar rede; o contrato C4 e a idempotência não mudam.
- **Negativas/custos:** PKI interna (CA, emissão, distribuição, rotação) para um único chamador;
  handshake novo no caminho do ack; testes precisam de CA efêmera; separar o listener do controle das
  sondas mexe na composição do `wyd-server`.
- **O que muda nos outros sistemas:** `wyd-server` e `wyd-admin` (código), `wyd-ops` (material, compose,
  CI, segredos); `wyd-portal`, `wyd-db`, `wyd-protocol`, `wyd-net`, `wyd-bots` e launcher não mudam.
  Detalhe por sistema e custo medido na fatia, §4 e §5.

## Decisões do dono (2026-12-07)

Todas decididas na aprovação. A coluna "Decisão" é o que vale; o dono recusou a recomendação apenas
na pergunta 5.

| # | Pergunta | Alternativas | Decisão |
|---|---|---|---|
| 1 | Escopo do mTLS | (a) só `admin → server`; (b) também `portal → admin`, reabrindo `LAC-ADM-04` | (a) — o portal é um chamador só, e o `LAC-ADM-04` já recusou PKI para ele |
| 2 | Sondas | (a) porta separada em HTTP; (b) TLS também nas sondas; (c) mesmo listener, TLS opcional | (a) — healthcheck de container não deve carregar certificado |
| 3 | Rotação | (a) restart (material no start); (b) hot reload por SIGHUP; (c) recarga por conexão | (a) — menor superfície; rotação a quente só com necessidade medida |
| 4 | CA | (a) script de CA interna (dev/CI, self-signed); (b) `step-ca`/CFSSL (dependência nova) | (a) — sem serviço novo; a CA é material de operação, não código |
| 5 | Obrigatoriedade | (a) mTLS já; (b) atrás de flag `WYD_SERVER_CONTROL_TLS=off` até o primeiro deploy não-loopback | **(a)** — divergência do dono em 2026-12-07: a flag de desligamento **não** existe; o controle só sobe com TLS e a CA entra junto com a primeira entrega |
| 6 | Dono da ADR | (a) `wyd-ops` com aprovação de `wyd-admin`/`wyd-server`; (b) `wyd-server` como dono | (a) — é transporte e operação; o contrato é do `wyd-admin` |

## Alternativas consideradas

| Alternativa | Por que não (proposta) |
|---|---|
| Manter HTTP + token para sempre | token em claro-serviço atravessa qualquer rede; o `ADR-OPS-0019` já prometeu mTLS |
| TLS sem certificado de cliente | autentica o servidor, não o chamador; não substitui o token nem o elo |
| mTLS no portal→admin agora | `LAC-ADM-04` recusou PKI para um chamador único; reabrir exige decisão própria |
| mTLS também no fio do jogo | o cliente original 7662 não fala TLS; quebraria o loop jogável |
| Service mesh (sidecar) | dependência de infraestrutura sem medição; o stage 0 é local |

## Como verificar (aceite de 2026-12-07)

A linha de base é a medição de 2026-12-07 desta página. A entrega da `FATIA-002` exige, no mínimo:

```bash
# 1. o listener do controle passa a ter TLS (antes: 0)
grep -rln 'TlsAcceptor' crates/wyd-server/src
# 2. o elo aponta para https e tem identidade de cliente (antes: http://)
grep -rn 'Identity\|add_root_certificate' crates/wyd-admin/src
# 3. handshake: positivo + negativos (sem cert, CA errada, hostname errado)
cargo test -p wyd-server --test controle_tls
# 4. o contrato não mudou
cargo test -p wyd-admin --test sistema kick_broadcast
# 5. gate
make gate-fast
```

O DoD completo — handshake positivo e negativos, ack `200`, `401`/`403` preservados, sondas verdes sem
certificado — é o `## DoD` da fatia: `planejamento-0.1.0/wyd-ops/docs/planos/fatia-002-mtls-admin-server.md`.

## Referências

- `ADR-OPS-0019` (codec binário; mTLS prometido no transporte).
- `ADR-OPS-0015` (superado; recusou migrar sem medição).
- `ADR-ADM-0001` (canal de controle HTTP síncrono com ack).
- `LAC-ADM-04` em `planejamento-0.1.0/wyd-admin/lacunas.md` (token no portal→admin; mTLS recusado).
- `wyd-docs/docs/sistemas/wyd-admin/arquitetura/contrato-c4.md` §4.4/§4.5 e `autenticacao-e-controle.md` §3.
- `ADR-OPS-0011` (inventário e ciclo de vida de segredos).
- Fatia: `planejamento-0.1.0/wyd-ops/docs/planos/fatia-002-mtls-admin-server.md`.
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.2.
