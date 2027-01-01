# WYD (Rust) — automações executadas pelo agente no ambiente de dev.
# Mapa das skills:
# Uso: `make doc-build` valida o site (link e âncora) antes de considerar qualquer issue pronta.

# Variáveis dos comandos
PYTHON ?= python
CARGO ?= cargo
NEXT ?= npm
NEXT_DIR ?= wyd-portal
PY_DIR ?= wyd-client/automacoes
UV ?= uv
ifeq ($(OS),Windows_NT)
PY_TMP :=
PY_ENV :=
PY_BASETEMP :=
else
PY_TMP ?= /var/tmp/wyd-pytest
PY_ENV := TMPDIR=$(PY_TMP)
PY_BASETEMP := --basetemp=$(PY_TMP)/basetemp
endif
DOCKER ?= docker


# Comandos
.PHONY: help \
		rust-fmt rust-lint rust-build rust-test-unit rust-test-integration rust-test-e2e rust-cov rust-cov-html rust-test-doc \
		next-fmt next-lint next-typecheck next-build next-test-unit next-test-integration next-test-e2e next-test next-cov \
		py-sync py-fmt py-lint py-typecheck py-test py-test-windows py-cov \
		db-seeds-check docker-deploy-local doc-build doc-serve

# help: exibe esta ajuda
# Valida se tudo que é alvo está em .PHONY, para evitar que make interprete como arquivo.
help:
	@$(PYTHON) -c 'import re, sys; pat = re.compile(r"^#\s*([a-z][a-z0-9-]*):\s*(.+)$$"); [print(f"  {m.group(1):<24} {m.group(2)}") for f in sys.argv[1:] for line in open(f, encoding="utf-8") if (m := pat.match(line.rstrip("\r\n")))]' $(MAKEFILE_LIST)
	@$(PYTHON) -c 'import re, sys; raw = open(sys.argv[1], encoding="utf-8").read(); clean = re.sub(r"\\\r?\n\s*", " ", raw); phony = {t for m in re.finditer(r"^\.PHONY:\s*(.+)$$", clean, re.MULTILINE) for t in m.group(1).split()}; [print(f"Erro: alvo {target} não está em .PHONY") for target in re.findall(r"^([a-z][a-z0-9-]*):", raw, re.MULTILINE) if target not in phony]' $(MAKEFILE_LIST)

# rust-fmt: formatação (skill: escrever-codigo-rust) — formata o código fonte do projeto
# Ambiente local: cargo fmt --all
# Ambiente de CI/Precommit: cargo fmt --all --check
rust-fmt:
	@$(CARGO) fmt --all

# rust-lint: lint (skill: escrever-codigo-rust) — clippy tratando warnings como erro
# Ambiente local: cargo clippy --all-targets
# Ambiente de CI/Precommit: cargo clippy --all-targets --all-features -- -D warnings
# Mesma regra do `rust-build`: sem `--workspace`, para não arrastar a janela Tauri em Linux.
rust-lint:
	@$(CARGO) clippy --all-targets --all-features -- -D warnings

# rust-build: build (skill: escrever-codigo-rust) — compila o projeto
# Ambiente local: cargo check --all-targets (respeita `default-members`)
# Ambiente de CI/Precommit: cargo check --all-targets
# Sem `--workspace`: a janela Tauri (`wyd-launcher-ui`) é membro, mas só compila no Windows
# (`ADR-OPS-0001` e o comentário do `Cargo.toml` da raiz). `--workspace` a arrastava em Linux e o
# hook de pre-commit morria em `gdk-3.0 not found`, que não existe no host.
rust-build:
	@$(CARGO) check --all-targets

# rust-test-unit: test (skill: escrever-testes) — testes de unidade de lib e bins com cargo test
# Ambiente local: cargo test --workspace --exclude wyd-launcher-ui --locked --lib --bins
# Ambiente de CI/Precommit: cargo test (a matriz do CI usa cargo test, não nextest)
rust-test-unit:
	$(CARGO) test --workspace --exclude wyd-launcher-ui --locked --lib --bins

# rust-test-integration: test (skill: escrever-testes) — todos os alvos de teste; requer banco PostgreSQL preparado
# Ambiente local: cargo test --workspace --exclude wyd-launcher-ui --all-features --no-fail-fast --tests
# Ambiente de CI/Precommit: mesmos flags do CI (cargo test, sem nextest)
# O banco precisa estar preparado fora do Makefile; não há alvo local de subida.
rust-test-integration:
	$(CARGO) test --workspace --exclude wyd-launcher-ui --all-features --no-fail-fast --tests

# rust-test-e2e: test (skill: escrever-testes) — executa o alvo e2e do wyd-server (inclui os testes PG)
# Ambiente local: cargo test -p wyd-server --all-features --test e2e
# Ambiente de CI/Precommit: o CI roda os e2e nos jobs de banco/portal
rust-test-e2e:
	@$(CARGO) test -p wyd-server --all-features --test e2e

# rust-cov: cov (skill: escrever-testes) — gera relatório de cobertura de testes com cargo llvm-cov
# Ambiente local: cargo llvm-cov --workspace --exclude wyd-launcher-ui --all-targets --lcov --output-path target/lcov.info --all-features --ignore-run-fail
# Ambiente de CI/Precommit: o CI usa cargo llvm-cov no job de cobertura
rust-cov:
	@$(CARGO) llvm-cov --workspace --exclude wyd-launcher-ui --all-targets --lcov --output-path target/lcov.info --all-features --ignore-run-fail

# rust-cov-html: cov (skill: escrever-testes) — gera relatório de cobertura de testes em HTML com cargo llvm-cov
# Ambiente local: cargo llvm-cov --workspace --exclude wyd-launcher-ui --all-targets --html --output-dir target/cov-html --all-features --ignore-run-fail
# Ambiente de CI/Precommit: não usar (HTML é para leitura local)
rust-cov-html:
	@$(CARGO) llvm-cov --workspace --exclude wyd-launcher-ui --all-targets --html --output-dir target/cov-html --all-features --ignore-run-fail

# doc-build: documentação (skill: escrever-documentacao) — monta o site com o Zensical
# Ambiente local: cd wyd-docs && uv run zensical build --clean --strict
# Ambiente de CI/Precommit: o check obrigatório `gate-docs` (job `verificar`) roda o mesmo build
# O site tem projeto uv próprio (`wyd-docs/pyproject.toml` + `uv.lock`), sem depender do CLI
# `wyd-ops`. `strict = true` reprova link quebrado e âncora inexistente: o site valida a si mesmo.
doc-build:
	@cd wyd-docs && uv run zensical build --clean --strict

# doc-serve: documentação (skill: escrever-documentacao) — serve o site local com recarga
# Ambiente local: cd wyd-docs && uv run zensical serve
# Ambiente de CI/Precommit: não usar (é prévia local)
doc-serve:
	@cd wyd-docs && uv run zensical serve

# rust-test-doc: test (skill: escrever-testes) — executa todos os testes do projeto
# Ambiente local: cargo test --workspace --doc
# Ambiente de CI/Precommit: cargo test --workspace --doc --locked
rust-test-doc:
	@$(CARGO) test --workspace --doc

# next-fmt: formatação (skill: escrever-codigo-nextjs) — formata o código fonte do portal
# Ambiente local: npm --prefix wyd-portal run format
# Ambiente de CI/Precommit: npm --prefix wyd-portal run format:check
next-fmt:
	@$(NEXT) --prefix $(NEXT_DIR) run format

# next-lint: lint (skill: escrever-codigo-nextjs) — verifica lint e formatação do portal
# Ambiente local: npm --prefix wyd-portal run lint
# Ambiente de CI/Precommit: npm --prefix wyd-portal run lint:ci
next-lint:
	@$(NEXT) --prefix $(NEXT_DIR) run lint

# next-typecheck: typecheck (skill: escrever-codigo-nextjs) — checa tipos TypeScript
# Ambiente local: npm --prefix wyd-portal run typecheck
# Ambiente de CI/Precommit: npm --prefix wyd-portal run typecheck
next-typecheck:
	@$(NEXT) --prefix $(NEXT_DIR) run typecheck

# next-build: build (skill: next-build) — compila o portal Next.js
# Ambiente local: npm --prefix wyd-portal run build
# Ambiente de CI/Precommit: npm --prefix wyd-portal run build
next-build:
	@$(NEXT) --prefix $(NEXT_DIR) run build

# next-test-unit: test (skill: escrever-testes) — executa testes unitários com Vitest
# Ambiente local: npm --prefix wyd-portal run test:unit
# Ambiente de CI/Precommit: npm --prefix wyd-portal run test:unit
next-test-unit:
	@$(NEXT) --prefix $(NEXT_DIR) run test:unit

# next-test-integration: test (skill: escrever-testes) — executa testes de integração e contrato
# Ambiente local: npm --prefix wyd-portal run test:integration && npm --prefix wyd-portal run test:contrato:abuso
# Ambiente de CI/Precommit: npm --prefix wyd-portal run test:integration && npm --prefix wyd-portal run test:contrato:abuso
next-test-integration:
	@$(NEXT) --prefix $(NEXT_DIR) run test:integration
	@$(NEXT) --prefix $(NEXT_DIR) run test:contrato:abuso

# next-cov: cov (skill: escrever-testes) — gera relatório de cobertura do portal
# Ambiente local: npm --prefix wyd-portal run test:cov
# Ambiente de CI/Precommit: npm --prefix wyd-portal run test:cov
next-cov:
	@$(NEXT) --prefix $(NEXT_DIR) run test:cov

# next-test-e2e: test (skill: escrever-testes) — executa testes e2e do portal
# Ambiente local: npm --prefix wyd-portal run test:e2e
# Ambiente de CI/Precommit: npm --prefix wyd-portal run test:e2e
next-test-e2e:
	@$(NEXT) --prefix $(NEXT_DIR) run test:e2e

# next-test: test (skill: escrever-testes) — executa todos os testes do portal
# Ambiente local: npm --prefix wyd-portal run test
# Ambiente de CI/Precommit: npm --prefix wyd-portal run test
next-test:
	@$(NEXT) --prefix $(NEXT_DIR) run test

# py-sync: python (skill: escrever-codigo-python) — instala o ambiente da automacao com o lock
# Ambiente local: cd wyd-client/automacoes && uv sync --frozen
# Ambiente de CI/Precommit: nao usar (CI so muda com decisao propria)
py-sync:
	@cd $(PY_DIR) && $(UV) sync --frozen

# py-fmt: python (skill: escrever-codigo-python) — verifica a formatacao Ruff
# Ambiente local: cd wyd-client/automacoes && uv run ruff format --check
# Ambiente de CI/Precommit: nao usar (CI so muda com decisao propria)
py-fmt:
	@cd $(PY_DIR) && $(UV) run ruff format --check

# py-lint: python (skill: escrever-codigo-python) — lint Ruff da automacao
# Ambiente local: cd wyd-client/automacoes && uv run ruff check
# Ambiente de CI/Precommit: nao usar (CI so muda com decisao propria)
py-lint:
	@cd $(PY_DIR) && $(UV) run ruff check

# py-typecheck: python (skill: escrever-codigo-python) — mypy estrito da automacao
# Ambiente local: cd wyd-client/automacoes && uv run mypy
# Ambiente de CI/Precommit: nao usar (CI so muda com decisao propria)
py-typecheck:
	@cd $(PY_DIR) && $(UV) run mypy

# py-test: python (skill: escrever-codigo-python) — testes unitarios e de contrato da automacao
# Ambiente local: cd wyd-client/automacoes && uv run pytest tests/unidade tests/contrato tests/qualidade
# Ambiente de CI/Precommit: nao usar (CI so muda com decisao propria)
# No WSL/Linux o TMPDIR e o basetemp ficam fora do DrvFs e fora do repositorio (/var/tmp/wyd-pytest);
# o alvo remove o residuo. No Windows o pytest mantem o TMPDIR/TEMP padrao.
py-test:
	@if [ -n "$(PY_TMP)" ]; then mkdir -p $(PY_TMP); fi
	@cd $(PY_DIR) && $(PY_ENV) $(UV) run pytest $(PY_BASETEMP) tests/unidade tests/contrato tests/qualidade; rc=$$?; if [ -n "$(PY_TMP)" ]; then rm -rf $(PY_TMP); fi; exit $$rc

# py-test-windows: python (skill: escrever-codigo-python) — suite completa no Windows (inclui testes windows)
# Ambiente local: cd wyd-client/automacoes && uv run pytest
# Ambiente de CI/Precommit: nao usar (CI so muda com decisao propria)
# No WSL/Linux o TMPDIR e o basetemp ficam fora do DrvFs e fora do repositorio (/var/tmp/wyd-pytest);
# o alvo remove o residuo. No Windows o pytest mantem o TMPDIR/TEMP padrao.
py-test-windows:
	@if [ -n "$(PY_TMP)" ]; then mkdir -p $(PY_TMP); fi
	@cd $(PY_DIR) && $(PY_ENV) $(UV) run pytest $(PY_BASETEMP); rc=$$?; if [ -n "$(PY_TMP)" ]; then rm -rf $(PY_TMP); fi; exit $$rc

# py-cov: python (skill: escrever-codigo-python) — cobertura da automacao Python (piso 80% total e 90% dominio)
# Ambiente local: cd wyd-client/automacoes && uv run coverage run -m pytest && uv run coverage report
# Ambiente de CI/Precommit: nao usar (CI so muda com decisao propria)
# No WSL/Linux o TMPDIR e o basetemp ficam fora do DrvFs e fora do repositorio (/var/tmp/wyd-pytest);
# o alvo remove o residuo. No Windows o pytest mantem o TMPDIR/TEMP padrao.
py-cov:
	@if [ -n "$(PY_TMP)" ]; then mkdir -p $(PY_TMP); fi
	@cd $(PY_DIR) && $(PY_ENV) $(UV) run coverage run -m pytest $(PY_BASETEMP) && $(UV) run coverage report && $(UV) run coverage report --include='*/dominio/*' --no-skip-covered --fail-under=90; rc=$$?; if [ -n "$(PY_TMP)" ]; then rm -rf $(PY_TMP); fi; exit $$rc

# db-seeds-check: banco (skill: provar-schema) — sobe PostgreSQL descartável, aplica migrations e os sete seeds duas vezes e roda as consultas de aceite da §7
# Ambiente local: wyd-ops/scripts/ci/seeds-aceite.sh (usa initdb+psql do host; sem Docker)
# Ambiente de CI/Precommit: não usar (o CI tem job próprio de banco)
db-seeds-check:
	@wyd-ops/scripts/ci/seeds-aceite.sh

# docker-deploy-local: deploy (skill: escrever-infra) — faz deploy local do projeto
# Ambiente local: docker compose up
# Ambiente de CI/Precommit: docker compose up
docker-deploy-local:
	@$(DOCKER) compose build
	@$(DOCKER) compose up -d --wait db
	@$(DOCKER) compose run --rm db-init
	@$(DOCKER) compose up -d --wait
