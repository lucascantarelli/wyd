# WYD (Rust) — automações executadas pelo agente no ambiente de dev.
# Mapa das skills:
# Uso: `make check` antes de considerar qualquer issue pronta.

# Variáveis dos comandos
CARGO ?= cargo
NEXT ?= npm
NEXT_DIR ?= wyd-portal


# Comandos
.PHONY: help \
		rust-fmt rust-lint rust-build rust-test-unit rust-test-integration rust-test-e2e rust-cov rust-cov-html rust-test \
		next-fmt next-lint next-build next-test-unit next-test-integration next-test-e2e next-test

# help: exibe esta ajuda
# help: exibe a lista de todos os comandos do makefile
help:
	@python -c 'import re, sys; pat = re.compile(r"^#\s*([a-z][a-z0-9-]*):\s*(.+)$$"); seen = set(); [print(f"  {m.group(1):<24} {m.group(2)}") or seen.add(m.group(1)) for f in sys.argv[1:] for line in open(f, encoding="utf-8") if (m := pat.match(line.rstrip("\r\n"))) and not (m.group(1) == "help" and "help" in seen)]' $(MAKEFILE_LIST)

# help: exibe esta ajuda
# rust-fmt: formatação (skill: rust-code-quality) — formata o código fonte do projeto
# Ambiente local: cargo fmt --all
# Ambiente de CI/Precommit: cargo fmt --all --check
rust-fmt:
	$(CARGO) fmt --all

# help: exibe esta ajuda
# rust-lint: lint (skill: rust-code-quality) — clippy em todo o workspace tratando warnings como erro
# Ambiente local: cargo clippy --workspace --all-targets
# Ambiente de CI/Precommit: cargo clippy --workspace --all-targets -- -D warnings
rust-lint:
	$(CARGO) clippy --workspace --all-targets

# help: exibe esta ajuda
# rust-build: build (skill: rust-build) — compila o projeto
# Ambiente local: cargo check --workspace --all-targets
# Ambiente de CI/Precommit: cargo build --workspace --all-targets --locked
rust-build:
	$(CARGO) check --workspace --all-targets

# help: exibe esta ajuda
# rust-test: test (skill: rust-test) — executa os testes do projeto
# Ambiente local: cargo test --workspace --all-targets
# Ambiente de CI/Precommit: cargo test --workspace --all-targets --locked
rust-test-unit:
	$(CARGO) test --lib --workspace -j 4

# help: exibe esta ajuda
# rust-test-integration: test (skill: rust-test) — executa os testes de integração do projeto
# Ambiente local: cargo test --workspace --all-targets
# Ambiente de CI/Precommit: cargo test --workspace --all-targets --locked
rust-test-integration:
	$(CARGO) test --tests --workspace -j 4

# help: exibe esta ajuda
# rust-test-e2e: test (skill: rust-test) — executa os testes e2e do projeto
# Ambiente local:
# Ambiente de CI/Precommit:
rust-test-e2e:
	# Este comando ainda não está definidor, será questionado na análise.
	$(CARGO) test -p <app> --test e2e/**/* -- --nocapture
	$(CARGO) test -p <app> -p <app2> --all-targets -j 1 -- --nocapture
	$(CARGO) test --workspace --all-targets -j 1 -- --nocapture

# help: exibe esta ajuda
# rust-cov: cov (skill: rust-test) — gera relatório de cobertura de testes
# Ambiente local: llvm-cov --workspace --lcov --output-path target/lcov.info
# Ambiente de CI/Precommit: llvm-cov --workspace --locked --lcov --output-path target/lcov.info
rust-cov:
	$(CARGO) llvm-cov --workspace --lcov --output-path target/lcov.info

# help: exibe esta ajuda
# rust-cov-html: cov (skill: rust-test) — gera relatório de cobertura de testes em HTML
# Ambiente local: llvm-cov --workspace --html --open
# Ambiente de CI/Precommit: llvm-cov --workspace --locked --html --output-path target/cov-html
rust-cov-html:
	$(CARGO) llvm-cov --workspace --html --open

# help: exibe esta ajuda
# rust-test: test (skill: rust-test) — executa todos os testes do projeto
# Ambiente local: cargo test --workspace --all-targets
# Ambiente de CI/Precommit: cargo test --workspace --all-targets --locked
rust-test:
	$(CARGO) test --workspace --all-targets

# next-fmt: formatação (skill: next-code-quality) — formata o código fonte do portal
# Ambiente local: npm --prefix wyd-portal run format
# Ambiente de CI/Precommit: npm --prefix wyd-portal run format:check
next-fmt:
	$(NEXT) --prefix $(NEXT_DIR) run format

# next-lint: lint (skill: next-code-quality) — verifica lint e formatação do portal
# Ambiente local: npm --prefix wyd-portal run lint
# Ambiente de CI/Precommit: npm --prefix wyd-portal run lint:ci
next-lint:
	$(NEXT) --prefix $(NEXT_DIR) run lint

# next-typecheck: typecheck (skill: next-code-quality) — checa tipos TypeScript
# Ambiente local: npm --prefix wyd-portal run typecheck
# Ambiente de CI/Precommit: npm --prefix wyd-portal run typecheck
next-typecheck:
	$(NEXT) --prefix $(NEXT_DIR) run typecheck

# next-build: build (skill: next-build) — compila o portal Next.js
# Ambiente local: npm --prefix wyd-portal run build
# Ambiente de CI/Precommit: npm --prefix wyd-portal run build
next-build:
	$(NEXT) --prefix $(NEXT_DIR) run build

# next-test-unit: test (skill: next-test) — executa testes unitários com Vitest
# Ambiente local: npm --prefix wyd-portal run test:unit
# Ambiente de CI/Precommit: npm --prefix wyd-portal run test:unit
next-test-unit:
	$(NEXT) --prefix $(NEXT_DIR) run test:unit

# next-test-integration: test (skill: next-test) — executa testes de integração e contrato
# Ambiente local: npm --prefix wyd-portal run test:integration && npm --prefix wyd-portal run test:contrato:abuso
# Ambiente de CI/Precommit: npm --prefix wyd-portal run test:integration && npm --prefix wyd-portal run test:contrato:abuso
next-test-integration:
	$(NEXT) --prefix $(NEXT_DIR) run test:integration
	$(NEXT) --prefix $(NEXT_DIR) run test:contrato:abuso

# next-cov: cov (skill: next-test) — gera relatório de cobertura do portal
# Ambiente local: npm --prefix wyd-portal run test:cov
# Ambiente de CI/Precommit: npm --prefix wyd-portal run test:cov
next-cov:
	$(NEXT) --prefix $(NEXT_DIR) run test:cov

# next-test-e2e: test (skill: next-test) — executa testes e2e do portal
# Ambiente local: npm --prefix wyd-portal run test:e2e
# Ambiente de CI/Precommit: npm --prefix wyd-portal run test:e2e
next-test-e2e:
	$(NEXT) --prefix $(NEXT_DIR) run test:e2e

# next-test: test (skill: next-test) — executa todos os testes do portal
# Ambiente local: npm --prefix wyd-portal run test
# Ambiente de CI/Precommit: npm --prefix wyd-portal run test
next-test: next-test-unit next-test-integration next-test-e2e
