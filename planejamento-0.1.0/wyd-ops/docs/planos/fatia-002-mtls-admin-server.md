# Fatia `FATIA-002` — transporte mTLS do controle `admin → server`

> Pergunta: "o que a fase de mTLS do link interno entrega, o que ela custa, em que ordem entra e como provamos que terminou?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: arquitetura (coordenação cross-sistema); `wyd-ops` coordena, `wyd-server` e `wyd-admin` executam
> Base: `ADR-OPS-0022` (aceito em 2026-12-07); `ADR-ADM-0001`; `ADR-OPS-0011`; `wyd-admin/docs/arquitetura/contrato-c4.md` §4.4/§4.5; `wyd-server/docs/planos/reorganizacao-em-camadas.md`; `wyd-admin/docs/planos/reorganizacao-em-camadas.md`
> Revisado em: 2026-12-18

**Estado:** implementado em 2026-12-18 pela **opção B** aprovada pelo dono (sem alterar CI; o teste de handshake gera a CA efêmera com `rcgen`). O código do servidor e do admin, o script `wyd-ops/scripts/ca/gerar.sh`, o Compose/`.env.example` e o inventário `ADR-OPS-0011` entraram juntos; mTLS é obrigatório desde a primeira entrega (sem flag). Fica adiado por restrição de CI o job de CI com CA efêmera (item da opção A).
**Aceite:** **há**, em 2026-12-07 (ADR-OPS-0022 e §7 desta fatia).
**Issue:** [#443](https://github.com/lucascantarelli/wyd/issues/443) — reaberta em 2026-12-18 para corrigir o estado de "concluída" sem DoD.

## 1. Objetivo da fatia

Tornar verdadeira a promessa de transporte do `ADR-OPS-0022` no único elo interno que hoje carrega
credencial de serviço sobre rede: `wyd-admin` → `wyd-server`. A fatia **não muda** o contrato do
controle (HTTP/JSON, ack, idempotência, `401`/`403`, auditoria) e **não toca** o fio do jogo, o elo
portal→admin nem o TLS do PostgreSQL.

O foco é transporte, não funcionalidade. Se a fatia crescer para codec binário no controle, mTLS no
portal ou no cliente de jogo, ela deixa de ser esta fatia e precisa de outra decisão.

## 2. O que está prometido e não existe (medido em 2026-12-07)

```bash
$ grep -rn 'tonic\|prost\|grpc' Cargo.toml crates/*/Cargo.toml | wc -l
0
$ grep -rln 'TlsAcceptor\|rustls\|ServerConfig' crates/*/src | wc -l
0
$ grep -rln 'rustls\|Tls' crates/wyd-admin/src crates/wyd-server/src | wc -l
0
$ grep -rn '\.pem\|certificad\|openssl\|rcgen' docker-compose*.yml wyd-ops/scripts | wc -l
0
$ grep -o 'http://server-canal[^,]*' docker-compose.yml
http://server-canal-1:7101/internal/v1/control
http://server-canal-2:7102/internal/v1/control
$ grep -c '#\[test\]\|#\[tokio::test\]' crates/wyd-admin/tests/sistema/kick_broadcast.rs
12
```

> A medição acima é a linha de base de 2026-12-07 (o arquivo citado na época, `docker-compose.dev.yml`, não existe mais: hoje o Compose é `docker-compose.yml` + `docker-compose.override.yml`). O estado pós-execução de 2026-12-18 está no §12 e em `ADR-OPS-0022`.

| Premissa | Comando (2026-12-07) | Resultado |
|---|---|---|
| gRPC removido | `grep -rn 'tonic\|prost\|grpc' Cargo.toml crates/*/Cargo.toml \| wc -l` | `0` |
| nenhum listener TLS | `grep -rln 'TlsAcceptor\|rustls\|ServerConfig' crates/*/src \| wc -l` | `0` |
| admin/server sem TLS | `grep -rln 'rustls\|Tls' crates/wyd-admin/src crates/wyd-server/src \| wc -l` | `0` |
| nenhum material de certificado | `grep -rn '\.pem\|certificad\|openssl\|rcgen' docker-compose*.yml wyd-ops/scripts \| wc -l` | `0` |
| elo é `http://` na porta das sondas | `grep -o 'http://server-canal[^,]*' docker-compose.yml` (linha de base) | as duas URLs, sem `https` |
| cenários do elo hoje | `grep -c '#\[test\]\|#\[tokio::test\]' crates/wyd-admin/tests/sistema/kick_broadcast.rs` | `12` |

A promessa de mTLS no transporte está em `ADR-OPS-0022`; `LAC-ADM-04` recusou mTLS no portal→admin e prometeu token "sobre TLS", que também não existe.

## 3. Escopo proposto

| Sistema | Escopo | Fora de escopo |
|---|---|---|
| `wyd-server` | listener de controle em TLS 1.3 com certificado de cliente obrigatório; sondas seguem HTTP em bind separado; falhar fechado no boot se o material for inválido | codec binário no controle, mudança de ack/limites, fio do jogo |
| `wyd-admin` | identidade de cliente (cert+chave) e CA raiz no cliente do controle; `https://` no mapa; validação no boot | mudança de rotas, idempotência, timeout de 1,5 s |
| `wyd-ops` | script de CA/servidor/cliente para dev e CI, volume read-only no compose, env novo, segredo pelo `ADR-OPS-0011`, job de CI com CA efêmera | CA gerenciada (`step-ca`/CFSSL) sem decisão |
| `wyd-portal` | nada | mTLS no portal→admin (`LAC-ADM-04` vale) |
| `wyd-db`, `wyd-protocol`, `wyd-net`, `wyd-bots`, launcher | nada | TLS do Postgres, fio do jogo |

O token `WYD_SERVER_CONTROL_TOKEN` **permanece**: mTLS autentica o processo, o token autoriza o comando.

## 4. O que muda em cada sistema

- **`wyd-server` (implementado):** `crates/wyd-server/src/adaptador/entrada/http/controle_tls.rs` atende o
  controle em listener TLS 1.3 próprio (`WYD_SERVER_CONTROL_BIND`), com `WYD_SERVER_CONTROL_TLS_CERT`, `_KEY` e
  `_CA` validados no start (`bootstrap/controle_tls.rs`); as sondas seguem HTTP no bind separado de
  `WYD_SERVER_HEALTH_BIND`. Handshake recusado não vira `401`: não há HTTP. Fila, ack, limite de corpo e
  auditoria ficam idênticos.
- **`wyd-admin` (implementado):** `crates/wyd-admin/src/adaptadores/saida/wyd_server/{configuracao,cliente_controle}.rs`
  montam o cliente com `reqwest::Identity` e CA raiz, exigem `https://` no mapa e recusam boot sem material TLS;
  `PRAZO_CONTROLE` e a soma de `delivered_to` não mudam; falha de handshake continua saindo como `503` para o
  chamador, sem gravar `released_at`.
- **`wyd-ops` (implementado):** `wyd-ops/scripts/ca/gerar.sh` gera CA + servidor + cliente (material de dev em
  `.certs/`, montado read-only por arquivo no `docker-compose.yml`/`docker-compose.override.yml`, sem expor
  `ca.key`); `.env.example` ganhou as variáveis por tipo, nunca valor; o teste de handshake gera a CA efêmera
  com `rcgen` em processo (opção B, sem job de CI nesta passada); segredos seguem o `ADR-OPS-0011`.
- **`wyd-portal`:** nenhuma linha. Se o dono decidir incluir o elo portal→admin (pergunta 1), o custo é
  uma segunda fatia, não esta.
- **`wyd-db`:** nenhuma linha. TLS do PostgreSQL é assunto de conexão, não deste elo.

## 5. Custo

- **Código:** 2 crates, cerca de 7 arquivos (4 no `wyd-server`, 3 no `wyd-admin`) e 1 script de material.
  Dependências novas: `rustls`, `tokio-rustls` e `rcgen` (teste).
- **Testes:** 1 alvo de integração TLS com CA efêmera — 1 positivo (ack `200 {delivered_to}`) e 3
  negativos (sem certificado, CA errada, hostname errado).
- **Custo escondido — cenários de `kick_broadcast.rs` reescritos na entrega.** A previsão original era
  mantê-los num servidor falso HTTP; na execução de 2026-12-18 eles passaram a exercitar o
  `ClienteControle` real com destinos `https://`, CA e identidade de cliente sobre um servidor TLS 1.3
  local com CA efêmera (`rcgen`) e certificado de cliente obrigatório, mantendo ack, `503`, timeout,
  soma de `delivered_to`, replay e concorrência. O handshake do `wyd-server` continua provado no alvo
  `controle_tls`, e o elo é provado cenário a cenário contra PostgreSQL 17 real (`--features pg`).
- **Infra e docs:** compose dev, job de CI, `contrato-c4` §6/autenticação, `devops`, `.env.example`,
  este ADR e esta página. Sem impacto em schema ou migration.
- **Ordem de grandeza:** 1 fatia conjunta (server + admin) e ~0,5 fatia de ops. Nenhuma estimativa é
  aprovada; o número é do agente, não do dono.

## 6. Onde entra na ordem

- **Fora do caminho wire-first `#416`.** mTLS não desbloqueia login, seleção ou entrada no mundo; a
  captura e o `EPROD` vêm antes.
- **Verificação de entrada:** antes do **primeiro deploy fora de loopback**. Hoje o compose escuta só em
  `127.0.0.x`; enquanto for assim, o token em HTTP não cruza fronteira de rede.
- **Posição proposta:** depois do `EPROD` mínimo e antes de qualquer ambiente publicado. Não é
  pré-requisito de captura, de schema nem de `EPROD`.

## 7. Decisões do dono (2026-12-07)

Todas decididas junto com o aceite da ADR; a recomendação do agente foi seguida, exceto na pergunta 5.

| # | Pergunta | Alternativas | Decisão |
|---|---|---|---|
| 1 | Escopo | (a) só `admin → server`; (b) também `portal → admin` | (a), mantendo `LAC-ADM-04` |
| 2 | Sondas | (a) porta separada em HTTP; (b) TLS nas sondas; (c) listener único com TLS opcional | (a) |
| 3 | Rotação | (a) restart; (b) hot reload (SIGHUP); (c) recarga por conexão | (a) |
| 4 | CA | (a) script self-signed para dev/CI; (b) `step-ca`/CFSSL | (a) |
| 5 | Obrigatoriedade | (a) mTLS já; (b) flag `WYD_SERVER_CONTROL_TLS=off` até o primeiro deploy não-loopback | **(a)** — sem flag de desligamento; a CA e o material entram com a primeira entrega |
| 6 | Dono da ADR | (a) `wyd-ops` com aprovação de admin/server; (b) `wyd-server` | (a) |

## 8. DoD (quando aprovada)

1. Handshake positivo: `wyd-admin` com certificado válido recebe `200 {"delivered_to":1}` do controle
   TLS, e a auditoria registra a ação.
2. Negativos, cada um com saída literal: sem certificado de cliente, CA errada e hostname errado — os
   três falham no handshake e **nenhum** comando entra na fila.
3. Sondas `/health` e `/ready` respondem HTTP sem certificado, na porta separada.
4. `401` (token ausente/errado) e `403` (papel `member`) continuam com o mesmo status, sobre TLS.
5. Os cenários de `crates/wyd-admin/tests/sistema/kick_broadcast.rs` exercitam o `ClienteControle` real
   sobre HTTPS/mTLS (CA efêmera em `rcgen`, certificado de cliente obrigatório) e ficam verdes contra
   PostgreSQL 17 real: `cargo test -p wyd-admin --features pg --test sistema kick_broadcast -- --test-threads=1`
   (12/12; alvo `sistema` 97/97).
6. `make doc-build` verde no mesmo ciclo.

## 9. Evidência ao fechar

- saída literal dos testes de handshake (1 positivo + 3 negativos);
- saída literal de `cargo test -p wyd-admin --features pg --test sistema kick_broadcast -- --test-threads=1`
  com os cenários (12/12 em PostgreSQL 17 descartável, e alvo `sistema` 97/97);
- `grep -rln 'TlsAcceptor' crates/wyd-server/src` e `grep -rn 'Identity' crates/wyd-admin/src`
  mostrando os arquivos que antes não existiam;
- diff restrito a `crates/wyd-server`, `crates/wyd-admin`, `wyd-ops/scripts`, compose dev, `.env.example`
  e documentação dona;
- resultado de `make doc-build`.

## 10. Donos e skills

| Papel | Responsabilidade | Skills |
|---|---|---|
| `wyd-ops` | dono da ADR, material de certificado, compose e CI | `planejar-sistema`, `auditar-planejamento` |
| `wyd-server` | acceptor e verificação de cliente; separar sondas | `planejar-sistema`, `implementar-rota-admin` |
| `wyd-admin` | identidade de cliente e CA no elo | `implementar-rota-admin`, `planejar-sistema` |
| arquitetura | aprovar escopo, as 6 perguntas e a fronteira | `auditar-planejamento` |
| QA | repetir handshake e anti-skip | `auditar-planejamento` |

## 11. Referências

- `ADR-OPS-0022`: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0022-mtls-no-transporte-do-controle.md`.
- `ADR-OPS-0022`, `ADR-OPS-0011`, `ADR-ADM-0001`.
- `wyd-docs/docs/sistemas/wyd-admin/arquitetura/contrato-c4.md` §4.4/§4.5.
- `wyd-docs/docs/sistemas/wyd-admin/arquitetura/autenticacao-e-controle.md` §3.
- `planejamento-0.1.0/wyd-admin/lacunas.md` (`LAC-ADM-04`).
- `crates/wyd-server/src/adaptador/entrada/http/controle.rs`, `crates/wyd-server/src/adaptador/entrada/http/saude.rs`,
  `crates/wyd-admin/src/server/mod.rs`, `crates/wyd-admin/tests/sistema/kick_broadcast.rs`.
- Épica wire-first: `#416` (fora desta fatia).

## 12. O que permanece aberto

O **aceite está fechado** (2026-12-07) e a execução entrou em 2026-12-18 pela **opção B** aprovada pelo
	dono (sem alterar CI):

- **Feito na entrega:** listener TLS 1.3 do controle com certificado de cliente obrigatório; cliente do
  admin com CA raiz + identidade `https://`; script `wyd-ops/scripts/ca/gerar.sh`; Compose/override com
  material read-only e portas de controle `7111`/`7112`; `.env.example`; inventário `ADR-OPS-0011`; alvo
  `crates/wyd-server/tests/controle_tls.rs` (1 positivo + 3 negativos, sondas HTTP separadas e 401/403
  sobre TLS); issue [#443](https://github.com/lucascantarelli/wyd/issues/443) reaberta.
- **Verificação `pg` fechada em 2026-12-18:** `crates/wyd-admin/tests/comum/tls.rs` gera CA/servidor/
  cliente efêmeros (`rcgen`) e servidor TLS 1.3 com `WebPkiClientVerifier`; `kick_broadcast.rs` usa dois
  destinos `https://` (`1:1` e `1:2`) com `ClienteControle` real, token, CA e identidade de cliente. Em
  PostgreSQL 17.12 descartável (`provision apply` = 7 passos; `migrate up` = 39 aplicadas), o filtro
  `kick_broadcast` passou 12/12 e o alvo `sistema` completo passou 97/97, com `fmt`, `clippy -D warnings`
  e `git diff --check` verdes.
- **Adiado por restrição de CI:** o job de CI com CA efêmera (item da opção A). O teste de handshake gera
  a CA efêmera com `rcgen` e roda no job de teste existente; incluir o job novo exige autorização de CI
  em etapa separada.
- **Fora de escopo (inalterado):** o elo portal→admin segue no token (`LAC-ADM-04`) e o fio do jogo
  segue sem TLS por desenho (decisão 1 da §7). Rotação é restart (decisão 3).
