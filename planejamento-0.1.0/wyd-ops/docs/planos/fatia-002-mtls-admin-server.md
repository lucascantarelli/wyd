# Fatia `FATIA-002` — transporte mTLS do controle `admin → server`

> Pergunta: "o que a fase de mTLS do link interno entrega, o que ela custa, em que ordem entra e como provamos que terminou?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: arquitetura (coordenação cross-sistema); `wyd-ops` coordena, `wyd-server` e `wyd-admin` executam
> Base: `ADR-OPS-0022` (aceito em 2026-12-07); `ADR-ADM-0001`; `ADR-OPS-0019`; `ADR-OPS-0011`; `wyd-admin/docs/arquitetura/contrato-c4.md` §4.4/§4.5; `wyd-server/docs/planos/reorganizacao-em-camadas.md`; `wyd-admin/docs/planos/reorganizacao-em-camadas.md`
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07) — nenhuma linha está implementada; a ADR foi aceita pelo dono e as seis perguntas da §7 estão decididas, com mTLS obrigatório desde a primeira entrega (sem flag).
**Aceite:** **há**, em 2026-12-07 (ADR-OPS-0022 e §7 desta fatia).
**Issue:** [#443](https://github.com/lucascantarelli/wyd/issues/443) — executa a fatia.

## 1. Objetivo da fatia

Tornar verdadeira a promessa de transporte do `ADR-OPS-0019` no único elo interno que hoje carrega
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
$ grep -o 'http://server-canal[^,]*' docker-compose.dev.yml
http://server-canal-1:7101/internal/v1/control
http://server-canal-2:7102/internal/v1/control
$ grep -c '#\[test\]\|#\[tokio::test\]' crates/wyd-admin/tests/sistema/kick_broadcast.rs
12
```

| Premissa | Comando (2026-12-07) | Resultado |
|---|---|---|
| gRPC removido | `grep -rn 'tonic\|prost\|grpc' Cargo.toml crates/*/Cargo.toml \| wc -l` | `0` |
| nenhum listener TLS | `grep -rln 'TlsAcceptor\|rustls\|ServerConfig' crates/*/src \| wc -l` | `0` |
| admin/server sem TLS | `grep -rln 'rustls\|Tls' crates/wyd-admin/src crates/wyd-server/src \| wc -l` | `0` |
| nenhum material de certificado | `grep -rn '\.pem\|certificad\|openssl\|rcgen' docker-compose*.yml wyd-ops/scripts \| wc -l` | `0` |
| elo é `http://` na porta das sondas | `grep -o 'http://server-canal[^,]*' docker-compose.dev.yml` | as duas URLs, sem `https` |
| cenários do elo hoje | `grep -c '#\[test\]\|#\[tokio::test\]' crates/wyd-admin/tests/sistema/kick_broadcast.rs` | `12` |

Promessas em aberto: `ADR-OPS-0019` promete mTLS no transporte mas seu "Como verificar" só procura
`grpc`/`tonic`; `ADR-OPS-0015` (superado) recusou migrar sem necessidade medida; `LAC-ADM-04` recusou
mTLS no portal→admin e prometeu token "sobre TLS", que também não existe.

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

- **`wyd-server`:** `crates/wyd-server/src/control/mod.rs` passa a atender conexões TLS; a composição em
  `crates/wyd-server/src/health/mod.rs` separa o bind das sondas do bind do controle; configuração nova
  (`WYD_SERVER_CONTROL_TLS_CERT`, `_KEY`, `_CA`) validada no start. Handshake recusado não vira `401`:
  não há HTTP. Fila, ack, limite de corpo e auditoria ficam idênticos.
- **`wyd-admin`:** `crates/wyd-admin/src/server/mod.rs` monta o cliente com `reqwest::Identity` e CA
  raiz; `PRAZO_CONTROLE` e a soma de `delivered_to` não mudam; falha de handshake continua saindo como
  `503` para o chamador, sem gravar `released_at`.
- **`wyd-ops`:** material de certificado nasce de script único (CA + servidor + cliente), montado
  read-only no `docker-compose.dev.yml`; `.env.example` ganha as variáveis por tipo, nunca valor; CI
  gera CA efêmera por execução; segredos seguem o `ADR-OPS-0011`.
- **`wyd-portal`:** nenhuma linha. Se o dono decidir incluir o elo portal→admin (pergunta 1), o custo é
  uma segunda fatia, não esta.
- **`wyd-db`:** nenhuma linha. TLS do PostgreSQL é assunto de conexão, não deste elo.

## 5. Custo

- **Código:** 2 crates, cerca de 7 arquivos (4 no `wyd-server`, 3 no `wyd-admin`) e 1 script de material.
  Dependências novas: `rustls`, `tokio-rustls` e `rcgen` (teste).
- **Testes:** 1 alvo de integração TLS com CA efêmera — 1 positivo (ack `200 {delivered_to}`) e 3
  negativos (sem certificado, CA errada, hostname errado).
- **Custo escondido — os cenários de `kick_broadcast.rs` NÃO são reescritos.** Eles cobrem ack,
  `503`, timeout e soma de `delivered_to` contra um servidor falso HTTP. Reescrevê-los para TLS não
  acrescenta cobertura de contrato e é o maior custo escondido da fase; o handshake é provado no alvo
  novo do `wyd-server`, e o elo continua provado pelos cenários no fake HTTP.
- **Infra e docs:** compose dev, job de CI, `contrato-c4` §6/autenticação, `devops`, `.env.example`,
  este ADR e esta página. Sem impacto em schema ou migration.
- **Ordem de grandeza:** 1 fatia conjunta (server + admin) e ~0,5 fatia de ops. Nenhuma estimativa é
  aprovada; o número é do agente, não do dono.

## 6. Onde entra na ordem

- **Fora do caminho wire-first `#416`.** mTLS não desbloqueia login, seleção ou entrada no mundo; a
  captura e o `EPROD` vêm antes.
- **Gate de entrada:** antes do **primeiro deploy fora de loopback**. Hoje o compose escuta só em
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
5. Os cenários de `crates/wyd-admin/tests/sistema/kick_broadcast.rs` continuam verdes, sem reescrita para TLS.
6. `make gate-fast` verde no mesmo ciclo.

## 9. Evidência ao fechar

- saída literal dos testes de handshake (1 positivo + 3 negativos);
- saída literal de `cargo test -p wyd-admin --test sistema kick_broadcast` com os cenários;
- `grep -rln 'TlsAcceptor' crates/wyd-server/src` e `grep -rn 'Identity' crates/wyd-admin/src`
  mostrando os arquivos que antes não existiam;
- diff restrito a `crates/wyd-server`, `crates/wyd-admin`, `wyd-ops/scripts`, compose dev, `.env.example`
  e documentação dona;
- resultado de `make gate-fast`.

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
- `ADR-OPS-0019`, `ADR-OPS-0015`, `ADR-OPS-0011`, `ADR-ADM-0001`.
- `wyd-docs/docs/sistemas/wyd-admin/arquitetura/contrato-c4.md` §4.4/§4.5.
- `wyd-docs/docs/sistemas/wyd-admin/arquitetura/autenticacao-e-controle.md` §3.
- `planejamento-0.1.0/wyd-admin/lacunas.md` (`LAC-ADM-04`).
- `crates/wyd-server/src/control/mod.rs`, `crates/wyd-server/src/health/mod.rs`,
  `crates/wyd-admin/src/server/mod.rs`, `crates/wyd-admin/tests/sistema/kick_broadcast.rs`.
- Épica wire-first: `#416` (fora desta fatia).

## 12. O que permanece aberto

O **aceite está fechado**: a ADR foi aceita pelo dono em 2026-12-07 e as seis perguntas da §7 estão
decididas — inclusive a pergunta 5, em **(a) mTLS já, sem flag de desligamento**. O que resta é
**execução**, não decisão:

- Nenhuma linha da fatia está implementada; é o que a issue [#443](https://github.com/lucascantarelli/wyd/issues/443)
  conduz, com o `## DoD` da §8 como critério de pronto.
- O material de CA, certificado e chave entra junto com a primeira entrega (decisão 4 da §7: script
  self-signed, sem `step-ca`); rotação é restart (decisão 3), então não há recarga a quente a projetar.
- Handshake positivo e os três negativos (sem certificado, CA errada, hostname errado) são
  pré-requisito do primeiro deploy fora de loopback, não de um passo posterior.
- O elo portal→admin segue no token (`LAC-ADM-04`) e o fio do jogo segue sem TLS por desenho — fora de
  escopo pela decisão 1 da §7.
