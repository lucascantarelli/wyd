# Retomada da `FATIA-002` — mTLS no controle `admin → server`

> Pergunta: "o que falta para cumprir a `FATIA-002`, quais são as opções de retomada e qual autorização em `wyd-ops` cada uma exige?"
> Público: dono do produto, arquitetura, `wyd-ops`, `wyd-admin` e `wyd-server`
> Dono: arquitetura e dono do produto; `wyd-ops` coordena o material e o compose
> Base: `planejamento-0.1.0/wyd-ops/docs/planos/fatia-002-mtls-admin-server.md`; `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0022-mtls-no-transporte-do-controle.md`; `ADR-OPS-0011`; `planejamento-0.1.0/GAP_INVENTORY.md`; `planejamento-0.1.0/wyd-ops/proximos-passos.md`; código e compose citados na §3
> Revisado em: 2026-12-18

**Estado:** aprovado e executado em 2026-12-18 pela **opção B** (sem alterar CI; o teste de handshake gera a CA efêmera com `rcgen`). O dono autorizou o script de CA em `wyd-ops/scripts/`, as mudanças de Compose/`.env.example`, a atualização do inventário `ADR-OPS-0011` e a reabertura da issue #443; a entrega está registrada na `FATIA-002` e no `GAP_INVENTORY.md`. As seções abaixo preservam a análise que embasou a decisão.

## 1. Fronteira

**Fecha:** como retomar a `FATIA-002` depois que a issue #443 foi fechada como concluída sem o DoD cumprido.
**Não reabre:** as seis decisões de 2026-12-07 (`ADR-OPS-0022` e plano §7): só `admin → server`; sondas em porta separada HTTP; rotação por restart; CA self-signed por script em dev/CI; mTLS obrigatório sem flag; `wyd-ops` dona da ADR.
**Não decide:** implementação, mudança de CI, reabertura da issue, prioridade sobre captura/`EPROD`/schema, TLS do Postgres, fio do jogo ou `portal → admin` (`LAC-ADM-04`).

## 2. Já decidido — não reabrir

| Item | Decisão vigente | Fonte |
|---|---|---|
| escopo | só `admin → server`; `portal → admin` fica em `LAC-ADM-04` | plano §7, pergunta 1 |
| sondas | porta separada, HTTP sem certificado | plano §7, pergunta 2 |
| rotação | restart do processo | plano §7, pergunta 3 |
| CA | script self-signed para dev/CI; sem `step-ca`/CFSSL | plano §7, pergunta 4 |
| obrigatoriedade | mTLS já, sem flag `WYD_SERVER_CONTROL_TLS=off`; material entra na primeira entrega | plano §7, pergunta 5 |
| dono | `wyd-ops`, com aprovação de admin/server | plano §7, pergunta 6 |
| token | `WYD_SERVER_CONTROL_TOKEN` permanece; mTLS autentica o processo, o token autoriza o comando | plano §3 |
| ordem | fora do caminho wire-first `#416`; antes do primeiro deploy fora de loopback | plano §6 |

## 3. O que faltava, medido em 2026-12-18 (linha de base anterior à entrega)

| Fato | Medição | Fonte |
|---|---|---|
| issue #443 | `closed`, `state_reason: completed`, fechada em 2026-12-11; 0 comentários; checklist do corpo só com o aceite da ADR marcado; handshake, sondas/401/403, 12 cenários e `make gate-fast` desmarcados | GitHub (`lucascantarelli`), consulta de 2026-12-18 |
| TLS no servidor | **0** arquivos com `TlsAcceptor`, `rustls` ou `ServerConfig` em `crates/wyd-server/src` | `grep -rlnE` (2026-12-18) |
| TLS no admin | **0** arquivos com `rustls`, `Tls`, `Identity` ou `add_root_certificate` em `crates/wyd-admin/src` | `grep -rlnE` (2026-12-18) |
| material de CA | **0** ocorrências de `.pem`, `certificad`, `openssl` ou `rcgen` em `docker-compose*.yml` e `wyd-ops/scripts` | `grep -rnE` (2026-12-18) |
| listener único | sondas e controle dividem o mesmo `TcpListener` em `WYD_SERVER_HEALTH_BIND` (7101/7102); `/health`, `/ready`, `/serv00.htm` e `/internal/v1/control` saem do mesmo bind | `crates/wyd-server/src/adaptador/entrada/http/mod.rs`; `bootstrap/processo.rs`; `bootstrap/configuracao.rs` |
| porta 80 | `docker-compose.override.yml` publica `127.0.0.1:80 → 7101` para `/serv00.htm`; como o controle está no mesmo listener, `/internal/v1/control` também responde na porta 80 (protegido pelo token) | `docker-compose.override.yml` |
| URLs do admin | `docker-compose.yml` usa `http://server-canal-1:7101/internal/v1/control` e `http://server-canal-2:7102/internal/v1/control`; `.env.example` usa `http://127.0.0.1:7101/...` e `7102` | `docker-compose.yml`; `.env.example` |
| cliente do admin | `reqwest::Client::builder().timeout(PRAZO_CONTROLE)` sem `Identity` nem CA raiz; `ConfigControle` aceita `http` e `https` | `crates/wyd-admin/src/adaptadores/saida/wyd_server/cliente_controle.rs`; `configuracao.rs` |
| dependências | `reqwest` do workspace já tem a feature `rustls`; `Cargo.lock` tem `rustls` e `tokio-rustls` como transitivos; **não** tem `rcgen`; `wyd-server` e `wyd-admin` não declaram `rustls`, `tokio-rustls` nem `rcgen` diretamente | `Cargo.toml`; `Cargo.lock`; `crates/*/Cargo.toml` |
| testes do elo | `crates/wyd-admin/tests/sistema/kick_broadcast.rs` tem **12** testes (`#[test]`/`#[tokio::test]`) contra `FakeControle` HTTP, sem TLS; `crates/wyd-server/tests/integracao/controle_http.rs` prova o controle no mesmo listener das sondas; não há teste de handshake TLS | `grep -cE` (2026-12-18); arquivos citados |
| CI | `.github/workflows/ci.yml` define `WYD_SERVER_CONTROL_TOKEN: dev-control-token` no job `bots_carga`; não há job nem material de CA | `.github/workflows/ci.yml` |
| scripts de `wyd-ops` | só `db-init.sh`, `scripts/monitoring/**` e `scripts/notificacao/*.mjs`; não há script de CA | `wyd-ops/scripts/` |
| inventário de segredos | `ADR-OPS-0011` tem linha para `WYD_SERVER_CONTROL_TOKEN`; não tem linha para CA, certificado ou chave do controle | `ADR-OPS-0011` |
| caminho citado no plano/ADR | plano §2/§4 e ADR §2 citam `docker-compose.dev.yml`; o repositório tem `docker-compose.yml` e `docker-compose.override.yml` (não existe `docker-compose.dev.yml`) | `glob docker-compose*.yml`; `grep` (2026-12-18) |

### 3.1 Consequências que a retomada precisa tratar

1. **Separar o controle das sondas.** Hoje a porta 80 publica o mesmo listener que atende `/internal/v1/control`. A decisão 2 (sondas em porta separada) exige um bind próprio para o controle em TLS; a porta 80 deve continuar apontando só para as sondas.
2. **mTLS obrigatório sem flag.** Se o código do servidor exigir certificado e o Compose não receber o material na mesma entrega, o controle para de subir ou de atender no dev. Código e material de `wyd-ops` precisam entrar juntos; não há caminho "HTTP até depois".
3. **Issue #443 não representa o estado real.** Está fechada como concluída com o DoD desmarcado. Retomar sem corrigir o estado deixa o registro falso; reabrir ou comentar exige autorização explícita de escrita no GitHub.
4. **O plano/ADR citam um compose que não existe.** Ao retomar, a referência a `docker-compose.dev.yml` deve ser corrigida para `docker-compose.yml`/`docker-compose.override.yml` na documentação dona.
5. **O antigo gate de domínios foi removido em 2027-01-01.** O corpo da issue #443 cita `make gate-fast`, comando que não existe mais; o plano §8 também não cita gate. Nada de gate é executado nem alterado aqui.

## 4. Opções de retomada

| Opção | O que entrega | Custo | O que desbloqueia | Autorização em `wyd-ops` | Risco |
|---|---|---|---|---|---|
| **A — fatia completa, com job de CI** | servidor TLS + cliente admin + script de CA + compose/env + job de CI com CA efêmera | 2 crates, ~7 arquivos, 1 script, 1 alvo de teste TLS (1 positivo + 3 negativos), compose/env, job de CI, docs; deps `rustls`, `tokio-rustls`, `rcgen` (teste); sem schema | cumpre a ADR-OPS-0022 e o DoD do plano; remove o controle da porta 80; habilita deploy fora de loopback | script, compose, `.env.example`, inventário `ADR-OPS-0011`, **mudança de CI** e reabertura da issue | CI não pode mudar nesta passada; exige duas autorizações separadas (ops e CI) |
| **B — fatia sem alterar CI (recomendada)** | mesmo código e mesmo material de dev no Compose; o teste de handshake gera a CA efêmera em processo com `rcgen` e roda no job de teste existente; sem job novo de CI | igual à A, sem o job de CI; o item "job de CI com CA efêmera" do plano §3 fica adiado | igual à A para runtime, testes e Compose; a ADR é cumprida no elo | script, compose, `.env.example`, inventário `ADR-OPS-0011` e reabertura da issue; **sem** mudança de CI | desvia do plano §3 no item "job de CI"; o dono precisa aceitar o desvio ou pedir a A depois |
| **C — só código, sem `wyd-ops` agora** | servidor TLS + cliente admin + teste com CA efêmera; sem script, compose ou env | 2 crates, ~7 arquivos, 1 alvo de teste; deps novas | só código e teste; não cumpre o DoD no Compose nem a ADR em runtime | nenhuma para o código; nenhuma para `wyd-ops` | **não recomendada**: com mTLS obrigatório sem flag, o Compose fica quebrado até a etapa de ops; só serve como branch/worktree preparatório, não como entrega |
| **D — adiar até o primeiro deploy fora de loopback** | nada agora; mantém HTTP + token em loopback | zero agora | nada; preserva a stack atual | nenhuma em `wyd-ops`; corrigir a issue #443 exige autorização no GitHub | a ADR fica descumprida; o token cruza a rede em claro se alguém publicar fora de loopback; a issue continua marcada como concluída |

**Recomendação: B.** É a única opção que cumpre o elo e o DoD sem alterar CI nesta passada: o teste de handshake gera a própria CA com `rcgen` e roda no job de teste que já existe; o material de dev entra pelo script de `wyd-ops` e pelo Compose. A ressalva é explícita: o plano §3 lista "job de CI com CA efêmera" no escopo de `wyd-ops`; a B adia esse item. Se o dono quiser o plano exatamente como aceito, a escolha é **A**, com a mudança de CI autorizada em etapa separada. **C** é recusada por deixar o Compose inconsistente; **D** só se o dono aceitar adiar a ADR e corrigir o estado da issue.

## 5. Autorização necessária em `wyd-ops`

Nenhum item abaixo foi executado. A regra do projeto é não criar scripts em `wyd-ops` sem autorização; a mudança de CI está proibida nesta passada.

1. **Criar o script de material de CA** em `wyd-ops/scripts/` (por exemplo `scripts/ca/gerar.sh`): CA self-signed, certificado/chave do servidor e certificado/chave do cliente, para dev e CI; sem `step-ca`/CFSSL; sem valor de segredo no repositório; material gerado em diretório ignorado pelo Git e montado read-only.
2. **Alterar `docker-compose.yml` e/ou `docker-compose.override.yml`:** montar o material read-only; adicionar as variáveis do servidor (`WYD_SERVER_CONTROL_BIND` e `WYD_SERVER_CONTROL_TLS_CERT`, `_KEY`, `_CA`) e do admin (CA raiz, certificado e chave do cliente); trocar `WYD_SERVER_CONTROL_URLS` para `https://` no novo bind de controle; manter as sondas em 7101/7102 e a porta 80 apontando só para as sondas.
3. **Alterar `.env.example`:** documentar as variáveis novas por tipo, nunca com valor; atualizar o exemplo de `WYD_SERVER_CONTROL_URLS` para `https://`.
4. **Atualizar o inventário do `ADR-OPS-0011`:** incluir linhas para a chave da CA, o certificado/chave do servidor e o certificado/chave do cliente (classe, emissor, consumidor, armazenamento, gatilho de rotação). O ADR exige a linha antes do uso.
5. **CI (somente na opção A):** adicionar job com CA efêmera em `.github/workflows/ci.yml`. **Não autorizado nesta passada**; exige autorização explícita em etapa separada.
6. **GitHub:** reabrir a issue #443 ou registrar comentário/nova issue corrigindo o estado de "concluída" para "retomada". Exige autorização explícita de escrita; nada foi alterado.
7. **Documentação dona:** corrigir a referência a `docker-compose.dev.yml` no plano e na ADR para os arquivos atuais; atualizar `devops`, `contrato-c4` §6/autenticação e `componentes.md` quando a entrega existir.

Não há mudança prevista em Dockerfile: o runtime do admin já instala `ca-certificates` para o `reqwest`/rustls; o servidor só lê o material montado. Confirmar na implementação se o crate TLS escolhido exigir algo a mais.

## 6. Decisão pedida ao dono

1. **Qual opção de retomada:** A (fatia completa, com job de CI), B (sem alterar CI; recomendada), C (só código, sem entrega no Compose) ou D (adiar)?
2. **Autoriza a criação do script de CA em `wyd-ops/scripts/` e a alteração de compose/`.env.example`/inventário `ADR-OPS-0011`?**
3. **Autoriza reabrir a issue #443 (ou registrar comentário/nova issue) para corrigir o estado de concluída?**
4. **Se a escolha for A, autoriza a mudança de CI em etapa separada?** Nesta passada, não.

## 7. O que esta proposta não decide

- Não implementa TLS, script, compose, env, CI nem documentação dona.
- Não reabre a issue #443 nem altera o GitHub.
- Não muda as seis decisões de 2026-12-07 nem o escopo da ADR-OPS-0022.
- Não decide prioridade sobre captura A1, `EPROD`, schema ou catálogo de mapas.
- Não estima prazo nem custo de hospedagem; o custo da §4 é contagem de arquivos e dependências, não estimativa aprovada.

## 8. Evidência da medição (2026-12-18)

- `grep -rlnE 'TlsAcceptor|rustls|ServerConfig' crates/wyd-server/src` → 0 arquivos.
- `grep -rlnE 'rustls|Tls|Identity|add_root_certificate' crates/wyd-admin/src` → 0 arquivos.
- `grep -rnE '\.pem|certificad|openssl|rcgen' docker-compose*.yml wyd-ops/scripts` → 0 ocorrências.
- `grep -cE '#\[(tokio::)?test\]' crates/wyd-admin/tests/sistema/kick_broadcast.rs` → 12.
- `grep -c 'name = "rcgen"' Cargo.lock` → 0; `rustls` → 1; `tokio-rustls` → 1.
- `glob docker-compose*.yml` → `docker-compose.monitoring.yml`, `docker-compose.override.yml`, `docker-compose.yml`; não existe `docker-compose.dev.yml`.
- Issue #443 consultada via GitHub: `closed`, `state_reason: completed`, `closed_at: 2026-12-11T22:36:46Z`, labels `area/wyd-ops` e `estado/aceita`, 0 comentários.
