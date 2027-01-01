# Pipeline de CI/CD — planejamento

> Pergunta: "quais workflows, jobs e checks o projeto precisa para provar CI, imagem, ambiente e deploy sem inventar métrica?"
> Público: Desenvolvimento, QA, arquitetura e agentes
> Dono: frente `wyd-ops`
> Base: `AGENTS.md` §7 e §9; `wyd-ops/docs/specs/requisitos.md` (`RF-OPS-001`, `RF-OPS-002`, `RF-OPS-006`, `RF-OPS-007`, `RNF-OPS-001`–`005`); `wyd-ops/docs/arquitetura/componentes.md`; `wyd-ops/docs/github-mapping.md`; `wyd-ops/auditoria-de-organizacao.md` §2–§3
> Revisado em: 2027-01-01

**Estado:** aceito (2026-11-26), reestruturado em 2027-01-01 — F0+F1 implementados; F2 parcial (Buildx/cache/atestados e digests) e F5 parcial (rulesets, allowlist e ADR). O que está no ar e o que falta estão em [DevOps](../../../../wyd-docs/docs/sistemas/wyd-ops/devops/index.md); este documento mantém o desenho e as decisões.

## 1. Escopo e dono

Este documento mantém o desenho e as decisões da esteira de CI/CD. O estado aplicado, os comandos e o que falta ficam em [DevOps](../../../../wyd-docs/docs/sistemas/wyd-ops/devops/index.md); a implementação de F0+F1 já foi feita, mas este arquivo não é o runbook. O dono da execução é `wyd-ops`; os sistemas consumidores continuam donos de seus próprios checks de código e de teste.

## 2. Estado medido dos workflows

| Workflow | Gatilho medido | Status | O que prova hoje |
|---|---|---|---|
| `.github/workflows/ci.yml` | push de branch de desenvolvimento/`develop`, PR, agenda semanal + dispatch | implementado | `verify` (reusable `_rust.yml`, 10 pacotes), `scripts / wyd-ops`, `cobertura` (`_cobertura.yml`, 9 crates), `bots / carga de processo` (compila com cache do `verify`), `launcher / teste`, `launcher / release`, `gate-code`, matriz `pg` (5), `dr`, `pg / compose-db`, `gate-db`, `verificar` (`gate-docs`), `audit e deny`, `portal / F1–F11` (setup-node direto; compila `wyd-admin` com cache), `revisão de dependência`, `lint de workflows`, `gate-security`, `construir e publicar` e `imagem` (fora da agenda) |
| `.github/workflows/_rust.yml` | `workflow_call` de `ci.yml` | implementado | verificação de um pacote Rust (fmt + clippy + testes), com cache por crate; PR só restaura |
| `.github/workflows/_cobertura.yml` | `workflow_call` de `ci.yml` | implementado | matriz de 7 crates sem banco + `wyd-db`/`wyd-admin` com PostgreSQL 17; artefato `cobertura-<crate>` por entrada |
| `.github/workflows/_notificar.yml` | `workflow_call` | implementado | aviso único do run (Slack, resumo, artefato e DORA) |
| `.github/workflows/pages.yml` | push em `develop` + dispatch | implementado | build do site e publicação no GitHub Pages |
| `.github/workflows/code-stable.yml` | schedule diário + dispatch | implementado | testes com Rust `stable` em `wyd-db`/`wyd-launcher`; não é check obrigatório e não grava cache |
| `.github/workflows/images.yml` | schedule semanal + dispatch | implementado | frescor do digest das imagens base (`check-image-freshness.sh`); não é check obrigatório |
| `.github/workflows/issue-status.yml` | eventos de issue e PR | implementado | sequência de labels `estado/*` e espelho no `Status` do Project; não é verificação de código |
| `.github/workflows/release.yml` | tag `v*` | implementado | assinatura e publicação do manifesto; sem binários até a F3 |

Fonte: `AGENTS.md` §4 e §9; `wyd-ops/docs/index.md`.

## 3. Checks obrigatórios em PR (aplicados)

`gate-code`, `gate-db`, `gate-docs` e `gate-security` são só os nomes dos checks obrigatórios nos rulesets (herdados do desenho anterior); o antigo gate de domínios do `wyd-ops` foi removido em 2027-01-01. Não há gate de domínios no CI.

| Check | Workflow/job | Bloqueante? | Observação |
|---|---|---|---|
| documentação | `ci.yml` / `gate-docs` | sim | job `verificar`; `docs-check` roda o build Zensical estrito em `wyd-docs/` (mesmo comando de `make doc-build`; sem gate de domínios desde 2027-01-01) |
| formatação, lint e unitários | `ci.yml` / `gate-code` | sim | `verify` em matriz de 10 pacotes via `_rust.yml` (inclui `wyd-captura`), `scripts` (Node/Ruff/shellcheck), `bots_carga` e launcher teste/release |
| PostgreSQL | `ci.yml` / `gate-db` | sim | `pg`: matriz `schema`, `reversibility`, `runner`, `provision`, `admin` em PG17; `compose-db` com action `imagem` e `dr` |
| segurança de dependências | `ci.yml` / `gate-security` | sim | `audit e deny`, `portal` (lint, typecheck, `test:cov`, `npm audit` de produção), `dependency-review` em PR e `workflow-lint`; `ci-integridade` confere pins, imagens e referências locais |
| cobertura de linha | `ci.yml` / `cobertura` | sim para todos os crates da matriz | `D-02 = B` executada: piso de 85% em 7 crates sem banco (`wyd-core`, `wyd-net`, `wyd-sim`, `wyd-bots`, `wyd-server`, `wyd-launcher`, `wyd-protocol`, com recortes de bin/gerado) e em `wyd-db`/`wyd-admin` com PostgreSQL 17; `wyd-db` medido 88,28% (2320 de 2628) em 2026-12-07; artefatos de 7 dias |
| build/fumaça da imagem do site | `ci.yml` / `imagem-docs` | não nesta fase | publicação no GHCR restrita a push não-PR; vira obrigatório na F2 |
| verificação de sistema | a definir por sistema | sim quando o sistema declarar a verificação fechado | não existe hoje para `wyd-net`, `wyd-core`, `wyd-server`, `wyd-portal`, etc. |

## 4. Checks por camada

| Camada | Comando ou evidência mínima | Dono |
|---|---|---|
| Documentação | `make doc-build` | `wyd-docs` + `wyd-ops` |
| Código Rust | `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` | sistema dono do crate |
| Schema PostgreSQL | migrations aplicadas do zero em PG17 + `sistema_pg` | `wyd-db` |
| Segurança | `cargo audit`, `cargo deny`, varredura de segredo, revisão de permissões | `wyd-ops` |
| Imagem | `docker buildx build`, fumaça HTTP 200, sem segredo na imagem | `wyd-ops` |
| Deploy | deploy em ambiente efêmero/staging, rollback validado, aprovação explícita | `wyd-ops` |

## 5. Boas práticas de GitHub Actions (obrigatórias)

- Permissões mínimas por workflow e por job (`permissions: contents: read` por padrão).
- Actions de terceiros pinadas por SHA, com versão em comentário.
- Usar actions oficiais pinadas para build/publicação (Buildx) e `run:` para login e operações de shell; não introduzir action de terceiro sem justificativa.
- `concurrency` com cancelamento em PR; não cancelar release/deploy sem decisão explícita.
- **Check obrigatório não pode ser filtrado por caminho**: jobs de verificação rodam em todo PR; imagem fica fora da agenda e não é obrigatória; nenhum workflow usa `paths:`.
- Segredos apenas em secret do GitHub ou `.env` local ignorado; nunca em workflow, log ou documento.
- Artefatos de cobertura com retenção definida e sem segredo.
- Proibido runner self-hosted em job que executa código de PR em repositório público.
- Toda mudança de workflow deve ser revisada como mudança de verificação, não como cosmética.

## 6. Skills que o agente deve carregar

Use `planejar-sistema` (abrir/fechar sistema, issue, frente ou decisão), `auditar-planejamento` (revisar página/workflow/ADR antes de aceitar) e `escrever-documentacao` (redação técnica); a organização está em `wyd-ops/docs/arquitetura/ia-e-skills.md`.

## 7. Cruzamento com auditoria e especificação

Requisitos em `wyd-ops/docs/specs/requisitos.md` (`RF-OPS-001/002/006/007`, `RNF-OPS-001`–`005`), invariantes em `docs/arquitetura/componentes.md`, alvos em `docs/planos/plano-de-testes.md`, nomes em `docs/github-mapping.md` e política em `docs/prioridade-do-projeto.md` (`D-02`, `D-05`, `D-06`); `auditoria-de-organizacao.md` §2–§3 cobre os contratos O1–O5.

## 8. Decisões aplicadas (2026-11-26)

1. **Required checks** — `gate-code`, `gate-db`, `gate-docs` e `gate-security` aplicados nos rulesets de `develop`/`main`; `strict=false` em `develop` e `true` em `main`; o job `imagem-docs` não é obrigatório até a F2. Ver `ADR-OPS-0003` e `ADR-OPS-0012`.
3. **Deploy** — adiado até a escolha do fornecedor de VPS; o contrato é Compose + imagem por SHA + smoke + rollback, sem workflow fictício. Ver `ADR-OPS-0007`.
4. **Branch e Pages** — `main` arquivada; `pages.yml` publica somente `develop` e a imagem do site só é publicada pelo job `imagem-docs` do `ci.yml` em `develop`; a migração para `main` fica para o release 0.1.0. Ver `ADR-OPS-0012`.
5. **Runner self-hosted** — proibido para código de PR; nenhum job usa runner self-hosted.
6. **Cache e artefatos** — `rust-cache` por crate, cobertura com 7 dias, GHCR público com Buildx/cache GHA e tags `SHA`/`develop`/`latest` em `develop`. Ver `ADR-OPS-0004`.
7. **Verificação de documentação** — `make doc-build` (Zensical `--strict`). Ver `ADR-OPS-0012`.
8. **Supply chain** — SHA completo, allowlist selecionada e `rust-cache` no commit peelado da tag v2.9.3. Ver `ADR-OPS-0008`.
9. **Actionlint** — dentro do check `gate-security`, imagem por digest. Ver `ADR-OPS-0012`.

## 8.1 Reestruturação de 2027-01-01

- Um único `verify` chama `_rust.yml` para 10 pacotes; `fmt` e `cli` deixaram de ser jobs separados (`wyd-captura` entra na matriz).
- `bots / carga de processo` e `portal / F1–F11` compilam próprios binários com o cache do `verify`; o job `build-binarios` e o artefato `binarios-linux` foram removidos.
- `pg / compose-db` constrói o `db-init` pela action `imagem` (cache GHA `wyd-db-init`, Trivy por digest) e sobe com `--no-build`.
- `setup-uv` centraliza Python/uv (`docs-check`, `scripts`, `pages`, `labels`, `issue-status`); o `portal` usa `actions/setup-node` direto com Node 26 e cache npm.
- `setup-rust` tem `salvar-cache` (`"false"` só restaura); PR nunca grava; `develop` grava; `code-stable` passa `"false"`. `testes-rust` repassa `crate` para a chave de cache.
- Notificação ganhou barras, cobertura média e cartão de indicadores; `ci-integridade` guarda `.github/` e `notificacao.test.mjs` guarda os domínios.
- Nenhum workflow de release foi criado; `release.yml` continua só em tag `v*`.

## 9. O que esta página não cobre

Runbook, estado aplicado, métricas e alteração operacional ficam em `devops/index.md`; segredos/DSN, criação de issue/label/milestone/commit/push/release/deploy, estratégia de teste por sistema (`estrategia-de-testes.md`) e baseline de segurança (`baseline-seguranca-monitoramento-deploy.md`) têm outros donos.
