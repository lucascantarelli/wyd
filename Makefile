# Fachada de comandos. Nenhuma lógica de negócio mora aqui: o gate é o CLI
# `wyd-ops` (Typer, em `wyd-ops/src/wyd_ops`), os scripts de CI são
# `wyd-ops/scripts/ci/*.sh` e o Compose é a definição do ambiente. `make` só evita
# decorar caminhos.

# Todos os crates são Rust portátil, inclusive o núcleo do `wyd-launcher` (sem
# Tauri nem `cfg(windows)`); o empacotamento NSIS, quando existir, é que exige
# Windows e terá alvo próprio. Aqui o launcher entra como qualquer outro crate.
CRATES := wyd-db wyd-ops-signer wyd-launcher wyd-protocol wyd-net wyd-core wyd-sim wyd-server wyd-admin wyd-bots
# A CLI de captura não está em `crates/`; entra nos mesmos alvos com caminho próprio.
CLI_TOOLS := wyd-client/tools
# Crates com teste que entram no `make test`; o `wyd-db` roda a `lib` e os
# contratos `contrato_migrations`/`contrato_api_migrate`/`contrato_api_provision`
# (os alvos PostgreSQL têm o job `pg` do `ci.yml`).
TEST_CRATES := wyd-ops-signer wyd-launcher wyd-protocol wyd-net wyd-core wyd-sim wyd-server wyd-admin wyd-bots

UV ?= uv
# `uv run --project` usa o ambiente de `wyd-ops/` sem exigir `cd`: um comando só
# para Makefile, CI e pre-commit.
WYD_OPS := $(UV) run --project wyd-ops wyd-ops

.PHONY: gate gate-fast gate-check layout test-gate prova-testes build fmt lint test docs docs-up docs-down db-up db-down db-test stack-up stack-down rollback

gate:
	docker compose --profile gate run --rm gate

# Checks nativos: não precisa de Docker nem de MkDocs; o build e os links ficam
# no `make gate`/CI. Use no ciclo curto do agente.
gate-fast:
	$(WYD_OPS) gate fast --root .

# Um domínio só, dentro do mesmo estágio da imagem que o `make gate` usa — serve
# quando o host não tem o Python do CLI: `make gate-check DOMINIO=rotulos`.
gate-check:
	@test -n "$(DOMINIO)" || { echo "uso: make gate-check DOMINIO=<domínio>"; exit 1; }
	docker compose --profile gate run --rm gate bash -lc "uv run --frozen wyd-ops gate check $(DOMINIO) --root /app --details"

# Só o layout: compara a árvore real com a página autoritativa e lista cada
# caminho fora do padrão. O `gate-fast` e o `gate` já o executam.
layout:
	$(WYD_OPS) gate check layout --root . --details

test-gate:
	$(UV) run --project wyd-ops pytest wyd-ops/tests

# Prova de fogo do domínio `testes`: soma um a cada citação real (plano-de-testes,
# estrategia, mapa-de-gaps, panorama e proposta) e à quebra por arquivo, exige que o
# `gate check testes` reprove nomeando arquivo, citado e medido, e devolve o arquivo
# ao original. Nenhum número é digitado aqui: vem do próprio domínio. Segundos, não
# minutos — roda o check em processo, sem subprocesso por caso.
prova-testes:
	$(WYD_OPS) gate prova --root .

build:
	@for c in $(CRATES); do \
		cargo build --manifest-path crates/$$c/Cargo.toml || exit 1; \
	done
	cargo build --manifest-path $(CLI_TOOLS)/Cargo.toml --locked

fmt:
	@for c in $(CRATES); do \
		cargo fmt --manifest-path crates/$$c/Cargo.toml -- --check || exit 1; \
	done
	cargo fmt --manifest-path $(CLI_TOOLS)/Cargo.toml -- --check

lint:
	@for c in $(CRATES); do \
		cargo clippy --manifest-path crates/$$c/Cargo.toml --all-targets -- -D warnings || exit 1; \
	done
	cargo clippy --manifest-path $(CLI_TOOLS)/Cargo.toml --all-targets -- -D warnings

test:
	cargo test --manifest-path crates/wyd-db/Cargo.toml --lib
	cargo test --manifest-path crates/wyd-db/Cargo.toml --test contrato_migrations --locked
	cargo test --manifest-path crates/wyd-db/Cargo.toml --test contrato_api_migrate --locked
	cargo test --manifest-path crates/wyd-db/Cargo.toml --test contrato_api_provision --locked
	@for c in $(TEST_CRATES); do \
		cargo test --manifest-path crates/$$c/Cargo.toml --locked || exit 1; \
	done
	cargo test --manifest-path $(CLI_TOOLS)/Cargo.toml --locked

docs:
	docker compose -f docker-compose.yml -f docker-compose.dev.yml up -d docs --build

docs-up:
	docker compose pull docs
	docker compose up -d --no-build --wait docs

docs-down:
	docker compose down

db-up:
	docker compose --profile db up -d --wait db

db-down:
	docker compose --profile db down

# Banco descartável (tmpfs) para os alvos de sistema; não toca no volume do `db`.
db-test:
	wyd-ops/scripts/ci/db-schema-local.sh

# Stack completo de desenvolvimento: banco, bootstrap, gateway, portal, canais e docs.
stack-up:
	docker compose -f docker-compose.yml -f docker-compose.override.yml -f docker-compose.dev.yml --profile stack up -d --build

stack-down:
	docker compose -f docker-compose.yml -f docker-compose.override.yml -f docker-compose.dev.yml --profile stack down

rollback:
	@test -n "$(TAG)" || { echo "uso: make rollback TAG=<sha>"; exit 1; }
	WYD_DOCS_TAG=$(TAG) docker compose pull docs
	WYD_DOCS_TAG=$(TAG) docker compose up -d --no-build --wait docs
