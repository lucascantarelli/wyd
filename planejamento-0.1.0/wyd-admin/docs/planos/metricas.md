> Pergunta: "quanto do planejamento do `wyd-admin` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-admin` e quem acompanha o fechamento
> Dono: equipe do `wyd-admin`
> Base: [`plano-de-testes.md`](plano-de-testes.md); [`banco.md`](banco.md); `crates/wyd-admin/`; `lacunas.md`
> Revisado em: 2026-12-01; linhas de `src/` e `tests/` remedidas em 2026-12-04

**Estado:** proposto (2026-11-29; recontado em 2026-12-01) — a medição abaixo é do código entregue; o
aceite é do dono.

# `wyd-admin` — métrica do planejamento e do crate

Esta página mede as **páginas da árvore**, os **módulos e testes do crate** e o **estado das lacunas**.
Não mede tráfego de staff, latência nem operação.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e de `planejamento-0.1.0/wyd-admin/` | tráfego de staff e latência |
| módulos `.rs`, alvos de teste e cenários PostgreSQL | disponibilidade ou operação |
| rotas atendidas e cobertura de linha | qualidade de cada decisão de produto |

## 2. Painel medido em 2026-12-01 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas publicadas do sistema | **9** | `find wyd-docs/docs/sistemas/wyd-admin -name '*.md' \| wc -l` |
| páginas de planejamento do sistema | **19** | `find planejamento-0.1.0/wyd-admin -name '*.md' \| wc -l` |
| páginas totais do sistema | **28** | `find wyd-docs/docs/sistemas/wyd-admin planejamento-0.1.0/wyd-admin -name '*.md' \| wc -l` |
| páginas com cabeçalho de 5 campos | **26** | `grep -rl '^> Pergunta:' wyd-docs/docs/sistemas/wyd-admin planejamento-0.1.0/wyd-admin/docs \| wc -l` |
| páginas em `docs/planos/` | **3** | `find planejamento-0.1.0/wyd-admin/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **12** | `find planejamento-0.1.0/wyd-admin/docs/roadmap -name '*.md' \| wc -l` |
| arquivos `.rs` em `crates/wyd-admin/src` | **33** | `find crates/wyd-admin/src -name '*.rs' \| wc -l` |
| arquivos do crate fora de `target/` | **41** | `find crates/wyd-admin -type f -not -path '*/target*/*' \| wc -l` |
| linhas em `src/` | **8.797** | `find crates/wyd-admin/src -name '*.rs' -exec cat {} + \| wc -l` |
| linhas em `tests/` | **4.569** | `wc -l crates/wyd-admin/tests/sistema/*.rs \| tail -n 1` |
| alvos `[[test]]` no `Cargo.toml` | **0** | `grep -c '\[\[test\]\]' crates/wyd-admin/Cargo.toml` (o alvo `sistema` é descoberto) |
| arquivos em `crates/wyd-admin/tests/` | **8** | `find crates/wyd-admin/tests -type f \| wc -l` (7 assuntos + `sistema.rs`) |
| testes unitários da lib | ver `ajustes-devops.md` §5.6 | `cargo test --locked --lib` |
| cenários PostgreSQL | **81** | soma dos sete assuntos de `tests/sistema/` (4+10+5+11+16+23+12) |
| cobertura de linha | **87,78%** | `cargo llvm-cov --features pg --all-targets --fail-under-lines 85` no job `coverage-admin` |
| rotas de ação atendidas | **11 de 11** | `crates/wyd-admin/src/http/mod.rs` e módulos `http/*` |
| rotas utilitárias atendidas | **3 de 3** | `/health`, `/ready`, `GET /actions/{key}` |

O alvo `sistema` traz os sete assuntos só com a feature `pg` — cada assunto tem
`#![cfg(feature = "pg")]`, e é isso que substitui o `required-features` que existia até 2026-12-11. Sem
`WYD_ADMIN_TEST_URL` e `WYD_DB_URL_ADMIN` o alvo reprova em vez de pular. O CI executa o alvo na
matriz `pg` e mede a cobertura no job `coverage-admin` (`.github/workflows/ci.yml`).

## 3. O que o código já entrega

- **Ações de staff:** moderação, carteira, canal, imposto, preço, kick e broadcast.
- **Custódia do mercado:** custodiar, entregar, devolver e cancelar, nas quatro rotas do C4.
- **Camada comum:** autenticação de serviço com dois tokens na rotação, idempotência durável em
  `ops.idempotency_record`, transação de 2 s, auditoria em `ops.audit_log`, log JSON sem PII e
  `/ready` com `SELECT` real.
- **Controle do `wyd-server`:** cliente HTTP síncrono com ack e prazo de 1,5 s, provado com dublê e
  servidor local.

As 10 fatias `ADM-01`–`ADM-10` estão entregues e registradas em `docs/roadmap/roadmap.md`; as
pendências de operação e de terceiros não são medidas por esta página.

## 4. Cenários PostgreSQL por alvo

| Alvo | Cenários |
|---|---:|
| `integracao_pg` | 23 |
| `custodia` | 11 |
| `canais` | 10 |
| `economia` | 16 |
| `kick_broadcast` | 12 |
| `auditoria` | 4 |
| **Total** | **76** |

## 5. O que a métrica não mede

- **Tráfego e capacidade:** o pool de 10 conexões não foi medido contra carga real; é risco de
  operação, não um número desta página.
- **`wyd-server` real:** o endpoint de controle ainda é obrigação do plano daquele sistema; o elo do
  admin é provado com dublê.
- **Coletor de log:** o evento sai no `stdout`; o envio a um agregador é operação do `wyd-ops`.
- **Decisão de MFA:** `A20` decidida; implementação continua no portal.

## 6. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página.
