# DevOps — CI/CD, containers e operação local

> Pergunta: "quais workflows existem, o que cada check prova, como rodar local e como reverter?"
> Público: Desenvolvimento, operação, arquitetura e agentes
> Dono: `wyd-ops`

**Estado:** aceito.

## 1. Workflows

| Workflow | Gatilho | Jobs |
|---|---|---|
| `ci.yml` | push de branch de desenvolvimento/`develop`, PR, agenda semanal e dispatch | `verify` (reusable `_rust.yml`, 10 pacotes), `scripts / wyd-ops`, `cobertura` (`_cobertura.yml`), `bots / carga de processo`, `launcher / teste`, `launcher / release`, `gate-code`, `pg` (matriz de 5), `dr / backup-restore`, `pg / compose-db`, `gate-db`, `verificar` (`gate-docs`), `audit e deny`, `portal / F1–F11`, `revisão de dependência`, `lint de workflows`, `gate-security`, `construir e publicar`, `imagem` (matriz de 3) e `notificar resultado` |
| `pages.yml` | push em `develop` e dispatch | `publicar no GitHub Pages` (`docs-check`, artefato e `deploy-pages`) |
| `code-stable.yml` | agenda diária e dispatch | testes com Rust `stable`; sinal não bloqueante, não grava cache |
| `issue-status.yml` | issue e PR | `sincronizar estado` (labels e Project); `metadados do PR` |
| `release.yml` | tag `v*` e dispatch | assina e publica o manifesto (fora do desenvolvimento) |
| `images.yml` / `labels.yml` | agenda semanal e dispatch | frescor do digest das bases / catálogo de labels |

Os checks obrigatórios são `gate-code`, `gate-db`, `gate-docs` e `gate-security`. O nome é o do job agregador; jobs internos podem mudar. `gate-*` são só os nomes herdados dos rulesets; não existe gate de domínios nem gate do `wyd-ops` no CI. `ci.yml` não filtra por `paths`: check obrigatório filtrado ficaria pendente em PR que não toca o caminho.

## 2. O que cada check prova

- **`gate-code`**: `verify` (fmt, clippy `-D warnings`, testes em 10 pacotes), `scripts / wyd-ops` (Node, pytest, Ruff, shellcheck), `cobertura` (piso de 85%), `bots / carga de processo` (compila `wyd-server`/`wyd-bots` com cache e roda QA, carga e convivência) e os dois jobs do launcher.
- **`gate-db`**: matriz `pg` (`schema`, `reversibility`, `runner`, `provision`, `admin`), `pg / compose-db` (uid 10001, série como `wyd_migrator`, grants do `wyd_portal`) e `dr / backup-restore` em PostgreSQL 17.
- **`gate-docs`**: `docs-check` roda o build estrito do Zensical em `wyd-docs/`; link quebrado e âncora inexistente reprovam.
- **`gate-security`**: `audit e deny`; `portal / F1–F11` (setup-node direto, Biome, typecheck, `test:cov`, build, E2E Node/Playwright, `npm audit` de produção e `wyd-admin` compilado com cache do `verify`); `revisão de dependência` em PR; `lint de workflows` (actionlint por digest).

## 3. Operação local

```bash
make doc-build && make rust-fmt && make rust-lint # site estrito e Rust local
make rust-test-unit && make rust-test-integration
docker compose up -d --wait db && docker compose run --rm db-init
wyd-ops/scripts/ca/gerar.sh # material de dev do mTLS do controle em .certs/
docker compose up -d --wait # stack de dev; controle TLS em 7111/7112
```

O controle `admin → server` exige mTLS TLS 1.3 (`ADR-OPS-0022`): rode `wyd-ops/scripts/ca/gerar.sh`
antes do Compose. Sondas `/health`, `/ready` e `/serv00.htm` seguem HTTP em `7101`/`7102` e na porta
80; o controle vive em `7111`/`7112` (loopback), com `https://server-canal-1:7111` e
`https://server-canal-2:7112` nos containers. Trocar material exige restart; `ca.key` não é montada.
Rollback: `TAG=<sha> docker compose up -d --no-build`.

## 4. Segurança e branches

- Actions de terceiro pinadas por SHA de 40 hex; imagens por `tag@digest`; `GITHUB_TOKEN` começa em `contents: read`.
- `SLACK_CI_WEBHOOK` é opcional; sem ele, o aviso é ignorado.
- `develop` e `main` exigem PR e os quatro checks; `main` está arquivada até a `0.1.0`; `release.yml` só dispara em tag `v*` ou dispatch.

## 5. Pinos, imagens e dependências

- `imagem`: Buildx com cache GHA (`mode=max`), `no-cache-filters` em `runtime`, SBOM/provenance, Trivy por digest e fumaça HTTP.
- `base por digest` e `container sem root`: `FROM`/services por `tag@digest`; `pg / compose-db` prova `db-init` como uid 10001; `images.yml` confere digest semanalmente.
- `revisão de dependência` bloqueia HIGH em PR; `audit e deny` cobre advisories, bans, licenças e fontes; `portal / F1–F11` roda `npm audit` de produção.
- Dependabot cobre `github-actions`, `docker`, `docker-compose`, `cargo`, `npm` e `pip`; allowlist de actions: `docker/*`, `dtolnay/*`, `Swatinem/*`, `taiki-e/*` e `actions/*`.

## 6. Cache e artefatos

- **Rust**: `Swatinem/rust-cache` no `target/` da raiz, chave por `crate`/`chave-compartilhada` (o `testes-rust` repassa `crate`); PR só restaura; `develop` grava; `salvar-cache: "false"` desliga a gravação (`code-stable`). `bots / carga de processo` e `portal / F1–F11` compilam com o cache do `verify`; não existe artefato `binarios-linux`.
- **npm**: `actions/setup-node` direto no `portal`, Node 26, cache pelo `wyd-portal/package-lock.json`.
- **uv**: `setup-uv` cacheia `~/.cache/uv` por `**/uv.lock`; Python/uv ficam nele e no `docs-check`.
- **Cobertura**: artefato `cobertura-<crate>` por entrada de matriz (7 dias).
- **Docker**: `db-init` do `pg / compose-db` usa a action `imagem` com escopo `wyd-db-init` e `--no-build`.

## 7. Notificação e observabilidade

- Um aviso por run no último estágio (`_notificar.yml`), com permissões mínimas e `if: always()`.
- `wyd-ops/scripts/notificacao/` coleta pela API, modela, renderiza Markdown (`$GITHUB_STEP_SUMMARY` e artefato `resultado-<workflow>`) e Block Kit no Slack: estado, commit/PR/issue, tempo (pipeline × soma dos jobs × paralelismo), DORA, `log` por job, cobertura por crate com barra e jobs por domínio com tempo e barra.
- Job sem domínio em `DOMINIOS` reprova o run; o dashboard usa a lista de jobs como única fonte de nomes e não duplica job.

## 8. Reusáveis

- **Workflows**: `_rust.yml` (fmt + clippy + testes de um crate), `_cobertura.yml` (matriz de crates e banco), `_notificar.yml` (relatório único).
- **Actions**: `setup-rust`, `setup-uv`, `testes-rust`, `testes-pg`, `postgres-pronto`, `psql-pronto`, `grants-portal`, `docs-check`, `gate-agregado`, `imagem`, `resultado`.

## 9. Falha e diagnóstico

```bash
gh run view --log-failed
gh run list --workflow=ci.yml --limit 5
```

- `gate-code` agrega `verify`, `scripts`, `cobertura`, bots e launcher; `gate-db` agrega `pg`, `pg / compose-db` e `dr`; `gate-security` agrega `audit e deny`, `portal`, `revisão de dependência` (em PR) e `lint de workflows`.
- `notificar resultado` não é check obrigatório; falha nele indica domínio não mapeado, payload acima do limite do Block Kit ou webhook recusado.

## 10. Contrato de manutenção

- Job novo em workflow que notifica precisa de prefixo em `DOMINIOS` (`wyd-ops/scripts/notificacao/modelo.mjs`).
- `ci-integridade.test.mjs` reprova referência local ausente, action sem SHA, imagem de service sem digest, check obrigatório ausente, filtro `paths:` e `write-all`.
- Reusable muda o nome do check para `<chamador> / <job do reusable>`; os quatro checks obrigatórios continuam planos em `ci.yml` para não mudar o ruleset.
- O antigo **gate de domínios** do `wyd-ops` (`gate fast/full/check/prova`) e a montagem própria do site (`wyd-ops docs build`) foram removidos em 2027-01-01. O `wyd-ops` hoje é a CLI de `pr metadata`, `issue status`, `labels drift` e `version`; a documentação valida pelo Zensical estrito.

## 11. Medição de run real

- Nesta entrega não houve commit/push, então o CI simplificado ainda não rodou no GitHub. O último run real de `ci.yml` observado foi `52325889872` (`develop`, `af42c9d9`, `schedule`, 2026-12-28, 56 jobs, 4 min 37 s, falha no aviso), anterior à reestruturação; ele não mede o CI atual.
- A comparação de tempos e de cache do CI simplificado precisa de um run posterior ao push; registre aqui o ID, o SHA, o estado e o caminho crítico quando ele existir.

## 12. Regras de infraestrutura

### 12.1 Regras verificadas

- `Compose base sem build`: `db-init` usa imagem pré-construída (`wyd/wyd-db:dev`) pela action `imagem`, com `--no-build` no `up`.
- `Make como fachada`: comandos locais (`make doc-build`, `make rust-fmt`, ...) chamam os mesmos caminhos do CI.
- `workflow e action`: lógica de job fica no workflow; sequência reutilizável fica na action composta.
- `reusable workflow`: `_rust.yml`, `_cobertura.yml` e `_notificar.yml`; `release.yml` fica fora do fluxo de desenvolvimento.
- `script de CI`: `wyd-ops/scripts/ci/*.sh` é dono de papéis, série e shellcheck; o workflow não copia SQL.
- `gatilho, permissão, timeout e matriz`: todo job declara `timeout-minutes`; todo workflow declara `permissions` no topo; `concurrency` cancela run antigo quando seguro.
- `build estrito da documentação`: `make doc-build` e `docs-check` usam `zensical build --clean --strict`.
