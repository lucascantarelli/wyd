# Fachada de comandos. Nenhuma lógica de negócio mora aqui: o gate é o CLI
# `wyd-ops` (Typer, em `wyd-ops/src/wyd_ops`), os scripts de CI são
# `wyd-ops/scripts/ci/*.sh` e o Compose é a definição do ambiente. `make` só evita
# decorar caminhos.

# Workspace Cargo único na raiz (ADR-OPS-0001): um `Cargo.toml`, um `Cargo.lock` e
# uma toolchain. Os crates são membros; a CLI de captura entra como qualquer outro.
# `crates/wyd-launcher-ui` é membro, mas só compila no Windows (WebView2 + MSVC) e
# por isso fica fora dos alvos portáteis: `cargo build -p wyd-launcher-ui` é job do
# CI em `windows-latest`.
UI_EXCLUIDA := --exclude wyd-launcher-ui

UV ?= uv
# `uv run --project` usa o ambiente de `wyd-ops/` sem exigir `cd`: um comando só
# para Makefile, CI e pre-commit.
WYD_OPS := $(UV) run --project wyd-ops wyd-ops

.PHONY: env checa-sessao contas-dev gate gate-fast gate-check layout test-gate prova-testes build fmt lint test docs docs-build docs-up docs-down db-up db-init db-down db-test e2e-fronteira stack-up stack-down rollback

# O modelo de ambiente é um só (`.env.example` da raiz); o Next.js só lê `.env*` dentro
# de `wyd-portal/`, então este alvo deriva o `.env.local` do portal a partir do `.env`.
# Nada é sobrescrito por acidente: se o `.env.local` já existe, o alvo recusa; com
# `make env FORCE=1` o arquivo anterior vira `.env.local.bak-<data>` antes da escrita.
# Nenhum valor é impresso: segredo não aparece em log.
env:
	@test -f .env || { echo "falta .env: cp .env.example .env"; exit 1; }
	@if [ -e wyd-portal/.env.local ] && [ "$(FORCE)" != "1" ]; then \
	  echo "wyd-portal/.env.local já existe: nada foi escrito."; \
	  echo "  compare o atual com o modelo e, se quiser regerar, rode 'make env FORCE=1'"; \
	  echo "  (o arquivo atual vira wyd-portal/.env.local.bak-<data>)."; \
	  exit 1; \
	fi
	@tmp=wyd-portal/.env.local.novo; \
	for nome in DATABASE_URL SESSION_SECRET TERMS_VERSION MFA_KEY MARKET_JOB_TOKEN WYD_ADMIN_URL WYD_ADMIN_TOKEN WYD_OPS_METRICS_URL; do \
	  valor=$$(grep -E "^$$nome=" .env | head -1 | cut -d= -f2-); \
	  if [ -n "$$valor" ]; then printf '%s=%s\n' "$$nome" "$$valor"; fi; \
	done > "$$tmp"; \
	test -s "$$tmp" || { echo "falta valor no .env para as chaves do portal: nada foi escrito"; rm -f "$$tmp"; exit 1; }; \
	if [ -e wyd-portal/.env.local ]; then \
	  destino=wyd-portal/.env.local.bak-$$(date +%Y%m%d-%H%M%S); \
	  cp -p wyd-portal/.env.local "$$destino" && echo "backup: $$destino"; \
	fi; \
	mv "$$tmp" wyd-portal/.env.local
	@echo "wyd-portal/.env.local gerado a partir do .env ($(shell grep -cE '^[A-Za-z0-9_]+=' .env) variável(is) no modelo local)"
	@$(MAKE) --no-print-directory checa-sessao 2>/dev/null || \
	  echo "(aviso) o portal sobe, mas a sessão falha na primeira rota até SESSION_SECRET ser preenchido."

# O Compose aceita `SESSION_SECRET` vazia de propósito: ele interpola todo serviço, e
# exigir a variável ali quebraria `docker compose --profile db`, que não usa o portal.
# Quem exige é o caminho de dev. Vazio ou com menos de 32 caracteres conta como falta,
# o mesmo mínimo de `sessionSecret()` em `wyd-portal/src/bff/env.ts`. O valor vem do
# ambiente, se exportado, e do `.env` caso contrário — nunca é impresso.
# O login CPSock autentica contra `login:hash-argon2id` (`WYD_SERVER_ACCOUNTS`). O arquivo é
# gitignored, então numa árvore nova ele não existe e o canal loga `event=fatal motivo=contas …;
# login nao publicado`. Este alvo cria `crates/wyd-server/contas.dev` com a conta de dev, usando
# o `--hash-senha` da própria imagem: nenhum hash entra no repositório. Se o arquivo já existe,
# nada é sobrescrito — quem quiser outra conta edita o arquivo.
CONTA_DEV := teste01
SENHA_DEV := test
contas-dev:
	@if [ ! -s crates/wyd-server/contas.dev ]; then \
	  docker compose --profile stack build server-canal-1 || exit 1; \
	  hash=$$(docker run --rm wyd/server:dev --hash-senha '$(SENHA_DEV)') || exit 1; \
	  [ -n "$$hash" ] || { echo "o binário não devolveu hash: contas.dev não foi escrito"; exit 1; }; \
	  { echo "# dev: conta $(CONTA_DEV), senha $(SENHA_DEV); arquivo gitignored"; \
	    printf '%s:%s\n' '$(CONTA_DEV)' "$$hash"; } > crates/wyd-server/contas.dev; \
	  echo "crates/wyd-server/contas.dev criado (conta $(CONTA_DEV))"; \
	fi

MIN_CARACTERES_SESSAO := 32
checa-sessao:
	@valor="$${SESSION_SECRET:-$$(grep -E '^SESSION_SECRET=' .env 2>/dev/null | head -1 | cut -d= -f2- | tr -d '\r')}"; \
	if [ "$${#valor}" -lt "$(MIN_CARACTERES_SESSAO)" ]; then \
	  echo "SESSION_SECRET ausente ou com menos de $(MIN_CARACTERES_SESSAO) caracteres no .env."; \
	  echo "  Com ela vazia o portal sobe, mas a primeira rota de sessão falha."; \
	  echo "  Gere um valor:   openssl rand -hex 32"; \
	  echo "  E ponha no .env: SESSION_SECRET=<valor gerado>"; \
	  exit 1; \
	fi

gate:
	docker compose --profile gate run --rm gate

# Checks nativos: não precisa de Docker nem do build do site; o build e os links
# ficam no `make gate`/CI. Use no ciclo curto do agente.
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
	cargo build --workspace $(UI_EXCLUIDA) --locked

fmt:
	cargo fmt --all -- --check

lint:
	cargo clippy --workspace $(UI_EXCLUIDA) --all-targets --locked -- -D warnings

test:
	cargo test -p wyd-db --lib --locked
	cargo test -p wyd-db --test contrato_migrations --test contrato_api_migrate --test contrato_api_provision --locked
	cargo test --workspace $(UI_EXCLUIDA) --locked

# Build da árvore de trabalho: o Compose base carrega o override de dev sozinho.
docs:
	docker compose up -d docs --build

# Monta o site no host, sem Docker: `zensical build` estrito e publicação em `wyd-docs/site`.
docs-build:
	$(WYD_OPS) docs build

# Caminho da imagem publicada: só o arquivo base, sem o build do override.
docs-up:
	docker compose -f docker-compose.yml pull docs
	docker compose -f docker-compose.yml up -d --no-build --wait docs

docs-down:
	docker compose down

db-up:
	docker compose --profile db up -d --wait db

# Bootstrap do banco de desenvolvimento, depois do `db-up`: papéis com senha `test`
# (o portal do `make env` conecta como `wyd_portal`), série aplicada como
# `wyd_migrator` e seed DEV-ONLY. Idempotente; `build` pega mudança em `db-init.sh`.
db-init:
	docker compose --profile db build db-init
	docker compose --profile db run --rm db-init

db-down:
	docker compose --profile db down

# Banco descartável (tmpfs) para os alvos de sistema; não toca no volume do `db`.
db-test:
	wyd-ops/scripts/ci/db-schema-local.sh

# Fronteira de papel ponta a ponta: `wyd-admin` e portal reais contra um banco preparado —
# `db-test` descartável no host, PostgreSQL do job no CI (sem montar container).
# Prova 201 no cadastro de conta, `coin` 0 e `42501` no INSERT direto do `wyd_portal`.
e2e-fronteira:
	wyd-ops/scripts/ci/e2e-fronteira-papel.sh

# Stack completo de desenvolvimento: banco, bootstrap, gateway, portal, canais e docs.
#
# O `db-init` é pré-requisito e não um serviço que o `up` resolve sozinho: o `up` reaproveita o
# container one-shot que já existe e não reaplica a série, então um merge com migration nova
# deixava a stack servindo o código novo sobre o schema velho — foi assim que `/personagem/[id]`
# voltou a dar `42501` em 2026-12-10. O alvo `db-init` constrói a imagem (a série é embutida nela)
# e roda `run --rm`, que sempre aplica; com a série em dia sai `0 aplicada(s)` e nada muda.
#
# Espera máxima do `stack-up`, em segundos. O `--wait` do Compose só devolve quando todo
# serviço com healthcheck está `healthy` (e o serviço sem healthcheck está rodando); sem ele a
# stack subia pela metade e o erro só aparecia na primeira visita. Estourou o prazo, a receita
# mostra o estado de cada serviço que não ficou `healthy` e sai 1.
ESPERA_STACK ?= 180

stack-up: checa-sessao contas-dev db-init
	@docker compose --profile stack up -d --build --wait --wait-timeout $(ESPERA_STACK) \
	  || { \
	    echo "stack-up: algum servico nao ficou healthy em $(ESPERA_STACK)s. Estado agora:"; \
	    docker compose --profile stack ps --all \
	      --format 'table {{.Name}}\t{{.State}}\t{{.Status}}'; \
	    echo "db-init com exit 0 e esperado; o resto precisa estar running e healthy."; \
	    echo "Log do servico que falhou: docker compose logs --tail 50 <nome>"; \
	    echo "Para esperar mais: make stack-up ESPERA_STACK=300"; \
	    exit 1; \
	  }

stack-down:
	docker compose --profile stack down

rollback:
	@test -n "$(TAG)" || { echo "uso: make rollback TAG=<sha>"; exit 1; }
	WYD_DOCS_TAG=$(TAG) docker compose -f docker-compose.yml pull docs
	WYD_DOCS_TAG=$(TAG) docker compose -f docker-compose.yml up -d --no-build --wait docs
