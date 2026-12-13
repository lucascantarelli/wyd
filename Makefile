# WYD (Rust) — automações executadas pelo agente no ambiente de dev.
# Mapa das skills:
# Uso: `uv run --project wyd-ops wyd-ops gate fast` antes de considerar qualquer issue pronta.

# Variáveis dos comandos
PYTHON ?= python
CARGO ?= cargo
NEXT ?= npm
NEXT_DIR ?= wyd-portal
DOCKER ?= docker


# Comandos
.PHONY: help \
		rust-fmt rust-lint rust-build rust-test-unit rust-test-integration rust-test-e2e rust-cov rust-cov-html rust-test-doc \
		next-fmt next-lint next-typecheck next-build next-test-unit next-test-integration next-test-e2e next-test next-cov \
		py-cov db-up db-seeds-check db-deploy-check docker-deploy-local

# help: exibe esta ajuda
# Valida se tudo que é alvo está em .PHONY, para evitar que make interprete como arquivo.
help:
	@$(PYTHON) -c 'import re, sys; pat = re.compile(r"^#\s*([a-z][a-z0-9-]*):\s*(.+)$$"); [print(f"  {m.group(1):<24} {m.group(2)}") for f in sys.argv[1:] for line in open(f, encoding="utf-8") if (m := pat.match(line.rstrip("\r\n")))]' $(MAKEFILE_LIST)
	@$(PYTHON) -c 'import re, sys; raw = open(sys.argv[1], encoding="utf-8").read(); clean = re.sub(r"\\\r?\n\s*", " ", raw); phony = {t for m in re.finditer(r"^\.PHONY:\s*(.+)$$", clean, re.MULTILINE) for t in m.group(1).split()}; [print(f"Erro: alvo {target} não está em .PHONY") for target in re.findall(r"^([a-z][a-z0-9-]*):", raw, re.MULTILINE) if target not in phony]' $(MAKEFILE_LIST)

# rust-fmt: formatação (skill: rust-code-quality) — formata o código fonte do projeto
# Ambiente local: cargo fmt --all
# Ambiente de CI/Precommit: cargo fmt --all --check
rust-fmt:
	@$(CARGO) fmt --all

# rust-lint: lint (skill: rust-code-quality) — clippy tratando warnings como erro
# Ambiente local: cargo clippy --all-targets
# Ambiente de CI/Precommit: cargo clippy --all-targets --all-features -- -D warnings
# Mesma regra do `rust-build`: sem `--workspace`, para não arrastar a janela Tauri em Linux.
rust-lint:
	@$(CARGO) clippy --all-targets --all-features -- -D warnings

# rust-build: build (skill: rust-build) — compila o projeto
# Ambiente local: cargo check --all-targets (respeita `default-members`)
# Ambiente de CI/Precommit: cargo check --all-targets
# Sem `--workspace`: a janela Tauri (`wyd-launcher-ui`) é membro, mas só compila no Windows
# (`ADR-OPS-0001` e o comentário do `Cargo.toml` da raiz). `--workspace` a arrastava em Linux e o
# hook de pre-commit morria em `gdk-3.0 not found`, que não existe no host.
rust-build:
	@$(CARGO) check --all-targets

# rust-test-unit: test (skill: rust-test) — testes de unidade de lib e bins com nextest
# Ambiente local: cargo nextest run --workspace -E "kind(lib) + kind(bin)"
# Ambiente de CI/Precommit: cargo nextest run --workspace -E "kind(lib) + kind(bin)"
rust-test-unit:
	$(CARGO) nextest run --workspace -E "kind(lib) + kind(bin)"

# db-up: banco (skill: provar-schema) — sobe o `db` com `--wait` e aplica a série com o `db-init` one-shot
# Ambiente local: docker compose up -d --wait db, depois docker compose run --rm db-init
# Ambiente de CI/Precommit: não usar (o CI usa service container próprio)
db-up:
	@$(DOCKER) compose up -d --wait db
	@$(DOCKER) compose run --rm db-init

# db-seeds-check: banco (skill: provar-schema) — sobe PostgreSQL descartável, aplica migrations e os sete seeds duas vezes e roda as consultas de aceite da §7
# Ambiente local: wyd-ops/scripts/ci/seeds-aceite.sh (usa initdb do host; sem ele, container postgres:17)
# Ambiente de CI/Precommit: não usar (o CI tem job próprio de banco)
db-seeds-check:
	@wyd-ops/scripts/ci/seeds-aceite.sh

# db-deploy-check: banco (skill: docker-deploy) — recria o volume de dev, roda o deploy dos seeds e confere contagens e login do admin
# Ambiente local: wyd-ops/scripts/ci/seeds-deploy-local.sh (apaga o volume de desenvolvimento)
# Ambiente de CI/Precommit: não usar (destrutivo e exige Docker)
db-deploy-check:
	@wyd-ops/scripts/ci/seeds-deploy-local.sh

# rust-test-integration: test (skill: rust-test) — integração com nextest; sobe o banco antes
# Ambiente local: nextest cargo run --workspace --all-features --no-fail-fast -E 'kind(test)'
# Ambiente de CI/Precommit: cargo nextest run --workspace --all-features --no-fail-fast -E 'kind(test)'
# O pré-requisito `db-up` garante o `db` saudável e a série aplicada antes do primeiro teste.
rust-test-integration: db-up
	$(CARGO) nextest run --workspace --all-features --no-fail-fast -E 'kind(test)'

# rust-test-e2e: test (skill: rust-test) — executa os testes e2e do projeto
# Ambiente local: cargo nextest run --workspace --all-features -E "binary(e2e)"
# Ambiente de CI/Precommit: cargo nextest run --workspace --all-features -E "binary(e2e)"
rust-test-e2e:
	@$(CARGO) nextest run --workspace --all-features -E "binary(e2e)"

# rust-cov: cov (skill: rust-test) — gera relatório de cobertura de testes com nextest
# Ambiente local: cargo llvm-cov nextest --workspace --lcov --output-path target/lcov.info --all-features --ignore-run-fail
# Ambiente de CI/Precommit: cargo llvm-cov nextest --workspace --locked --lcov --output-path target/lcov.info --ignore-run-fail
rust-cov:
	@$(CARGO) llvm-cov nextest --workspace --lcov --output-path target/lcov.info --all-features --ignore-run-fail

# rust-cov-html: cov (skill: rust-test) — gera relatório de cobertura de testes em HTML com nextest
# Ambiente local: cargo llvm-cov nextest --workspace --html --output-dir target/cov-html --all-features --ignore-run-fail
# Ambiente de CI/Precommit: não usar (HTML é para leitura local)
rust-cov-html:
	@$(CARGO) llvm-cov nextest --workspace --html --output-dir target/cov-html --all-features --ignore-run-fail

# py-cov: cobertura do Python (skill: rust-test) — gera coverage.xml na raiz para o Coverage Gutters
# Ambiente local: cd wyd-ops && uv run pytest --cov --cov-report=xml:../coverage.xml
# Ambiente de CI/Precommit: não usar (o XML é para leitura local)
py-cov:
	@cd wyd-ops && uv run pytest --cov --cov-report=xml:../coverage.xml --cov-report=term-missing

# rust-test-doc: test (skill: rust-test) — executa todos os testes do projeto
# Ambiente local: cargo test --workspace --doc
# Ambiente de CI/Precommit: cargo test --workspace --doc --locked
rust-test-doc:
	@$(CARGO) test --workspace --doc

# next-fmt: formatação (skill: next-code-quality) — formata o código fonte do portal
# Ambiente local: npm --prefix wyd-portal run format
# Ambiente de CI/Precommit: npm --prefix wyd-portal run format:check
next-fmt:
	@$(NEXT) --prefix $(NEXT_DIR) run format

# next-lint: lint (skill: next-code-quality) — verifica lint e formatação do portal
# Ambiente local: npm --prefix wyd-portal run lint
# Ambiente de CI/Precommit: npm --prefix wyd-portal run lint:ci
next-lint:
	@$(NEXT) --prefix $(NEXT_DIR) run lint

# next-typecheck: typecheck (skill: next-code-quality) — checa tipos TypeScript
# Ambiente local: npm --prefix wyd-portal run typecheck
# Ambiente de CI/Precommit: npm --prefix wyd-portal run typecheck
next-typecheck:
	@$(NEXT) --prefix $(NEXT_DIR) run typecheck

# next-build: build (skill: next-build) — compila o portal Next.js
# Ambiente local: npm --prefix wyd-portal run build
# Ambiente de CI/Precommit: npm --prefix wyd-portal run build
next-build:
	@$(NEXT) --prefix $(NEXT_DIR) run build

# next-test-unit: test (skill: next-test) — executa testes unitários com Vitest
# Ambiente local: npm --prefix wyd-portal run test:unit
# Ambiente de CI/Precommit: npm --prefix wyd-portal run test:unit
next-test-unit:
	@$(NEXT) --prefix $(NEXT_DIR) run test:unit

# next-test-integration: test (skill: next-test) — executa testes de integração e contrato
# Ambiente local: npm --prefix wyd-portal run test:integration && npm --prefix wyd-portal run test:contrato:abuso
# Ambiente de CI/Precommit: npm --prefix wyd-portal run test:integration && npm --prefix wyd-portal run test:contrato:abuso
next-test-integration:
	@$(NEXT) --prefix $(NEXT_DIR) run test:integration
	@$(NEXT) --prefix $(NEXT_DIR) run test:contrato:abuso

# next-cov: cov (skill: next-test) — gera relatório de cobertura do portal
# Ambiente local: npm --prefix wyd-portal run test:cov
# Ambiente de CI/Precommit: npm --prefix wyd-portal run test:cov
next-cov:
	@$(NEXT) --prefix $(NEXT_DIR) run test:cov

# next-test-e2e: test (skill: next-test) — executa testes e2e do portal
# Ambiente local: npm --prefix wyd-portal run test:e2e
# Ambiente de CI/Precommit: npm --prefix wyd-portal run test:e2e
next-test-e2e:
	@$(NEXT) --prefix $(NEXT_DIR) run test:e2e

# next-test: test (skill: next-test) — executa todos os testes do portal
# Ambiente local: npm --prefix wyd-portal run test
# Ambiente de CI/Precommit: npm --prefix wyd-portal run test
next-test:
	@$(NEXT) --prefix $(NEXT_DIR) run test

# docker-deploy-local: deploy (skill: docker-deploy) — faz deploy local do projeto
# Ambiente local: docker compose up
# Ambiente de CI/Precommit: docker compose up
docker-deploy-local:
	@$(DOCKER) compose build
	@$(DOCKER) compose up -d --wait db
	@$(DOCKER) compose run --rm db-init
