# Imagem one-shot do banco de desenvolvimento: provisiona papéis, aplica a série de
# migrations pelo runner real (`wyd-db migrate up`, com ledger) e carrega `seeds/dev.sql`.
# Não é imagem de produção: o seed é DEV-ONLY e a DSN usa o superusuário do container
# descartável do compose.
#
#   docker build -f wyd-ops/wyd-db.Dockerfile -t wyd/db-init:dev .

FROM rust:1.100-slim-bookworm@sha256:e7e97f5b70b6b2ddad4aa07a235d2cf56863618ea254483aebf9e93fbac6f3bc AS build
WORKDIR /src
# O workspace da raiz lista todos os membros, então o build precisa do `Cargo.toml` da raiz,
# do `Cargo.lock` e do manifesto de cada membro. Duas camadas, como em `wyd-server.Dockerfile`:
#   1. manifesto, lock, toolchain, flags e um esqueleto de alvos vazio;
#   2. código real.
# A camada 1 compila o grafo externo uma vez; mudar só `db-init.sh` (ou qualquer fonte) não
# recompila mais as dependências, que era o custo do `COPY . .` de antes.
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
# As flags de `.cargo/config.toml` entram na impressão digital do rustc: sem o arquivo
# aqui, a camada 2 recompilaria tudo com outras flags.
COPY .cargo/config.toml .cargo/config.toml
COPY crates/wyd-admin/Cargo.toml crates/wyd-admin/Cargo.toml
COPY crates/wyd-bots/Cargo.toml crates/wyd-bots/Cargo.toml
COPY crates/wyd-core/Cargo.toml crates/wyd-core/Cargo.toml
COPY crates/wyd-db/Cargo.toml crates/wyd-db/Cargo.toml
COPY crates/wyd-launcher/Cargo.toml crates/wyd-launcher/Cargo.toml
COPY crates/wyd-launcher-ui/Cargo.toml crates/wyd-launcher-ui/Cargo.toml
COPY crates/wyd-net/Cargo.toml crates/wyd-net/Cargo.toml
COPY crates/wyd-protocol/Cargo.toml crates/wyd-protocol/Cargo.toml
COPY crates/wyd-server/Cargo.toml crates/wyd-server/Cargo.toml
COPY crates/wyd-sim/Cargo.toml crates/wyd-sim/Cargo.toml
COPY wyd-client/tools/Cargo.toml wyd-client/tools/Cargo.toml
# Esqueleto de alvos: o Cargo carrega todos os membros antes de compilar, então cada um
# precisa de um arquivo de lib, bin ou build. São vazios de propósito — nenhum código do
# projeto entra nesta camada. O `wyd-db` declara doze `[[test]]` com `path` explícito e o
# binário mora em `src/bin/wyd-db.rs`; um `src/main.rs` ali colide com o binário
# descoberto (`found duplicate binary name wyd-db`, medido no PR #505).
RUN set -eux; \
    for lib in crates/wyd-admin crates/wyd-bots crates/wyd-core crates/wyd-db \
               crates/wyd-launcher crates/wyd-net crates/wyd-protocol \
               crates/wyd-server crates/wyd-sim; do \
      mkdir -p "$lib/src"; printf '\n' > "$lib/src/lib.rs"; \
    done; \
    for bin in crates/wyd-admin crates/wyd-bots crates/wyd-launcher-ui \
               crates/wyd-server wyd-client/tools; do \
      mkdir -p "$bin/src"; printf 'fn main() {}\n' > "$bin/src/main.rs"; \
    done; \
    mkdir -p crates/wyd-db/src/bin; \
    printf 'fn main() {}\n' > crates/wyd-db/src/bin/wyd-db.rs; \
    mkdir -p crates/wyd-server/src/bin/ecap; \
    printf 'fn main() {}\n' > crates/wyd-server/src/bin/ecap/main.rs; \
    printf 'fn main() {}\n' > crates/wyd-server/src/bin/peer-a1.rs; \
    printf 'fn main() {}\n' > crates/wyd-launcher-ui/build.rs; \
    for teste in crates/wyd-db/tests/sistema/sistema_pg.rs \
                 crates/wyd-db/tests/sistema/reversibilidade_pg.rs \
                 crates/wyd-db/tests/sistema/runner_pg.rs \
                 crates/wyd-db/tests/sistema/provision_pg.rs \
                 crates/wyd-db/tests/sistema/sistema_sessoes.rs \
                 crates/wyd-db/tests/sistema/sistema_requisitos.rs \
                 crates/wyd-db/tests/sistema/sistema_stack_caps.rs \
                 crates/wyd-db/tests/unidade/unidade.rs \
                 crates/wyd-db/tests/contrato/contrato_migrations.rs \
                 crates/wyd-db/tests/contrato/contrato_api_migrate.rs \
                 crates/wyd-db/tests/contrato/contrato_api_provision.rs \
                 crates/wyd-db/tests/contrato/contrato_catalogo.rs; do \
      mkdir -p "$(dirname "$teste")"; printf '\n' > "$teste"; \
    done
# Cache do BuildKit só para download: `registry` e `git` sobrevivem ao rebuild; o
# `target` fica na camada, porque escrever o build nele custou +61 s na medição de
# 2026-12-09. O binário é copiado dentro do RUN antes do estágio terminar.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    cargo build --release --locked -p wyd-db --bin wyd-db
# Código real. As dependências já estão em `target/release`; o binário é copiado dentro do
# RUN antes do estágio de runtime.
COPY . .
# `COPY` preserva o mtime do arquivo, e o esqueleto da camada 1 foi escrito depois dos fontes
# do repositório: sem este `touch`, o Cargo considera o alvo falso atualizado e entrega o
# binário vazio (medido em 2026-12-09 no `wyd-server`, e aqui o mesmo risco vale).
RUN find crates wyd-client/tools -name '*.rs' -exec touch {} +
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    cargo build --release --locked -p wyd-db --bin wyd-db \
 && cp /src/target/release/wyd-db /usr/local/bin/wyd-db

FROM debian:bookworm-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e AS runtime

# `psql` aplica o seed depois do runner; o cliente do Debian fala com o servidor 17.
#
# O estágio se chama `runtime` porque o CI o exclui do cache de camada: camada
# cacheada mantém o `apt-get update` no índice antigo e a correção nunca entra na
# imagem (medido em 2026-12-09 com `libc6` e `util-linux`).
RUN apt-get update \
    && apt-get upgrade --yes \
    && apt-get install --yes --no-install-recommends postgresql-client ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=build /usr/local/bin/wyd-db /usr/local/bin/wyd-db
COPY crates/wyd-db/migrations /migrations
COPY crates/wyd-db/seeds/dev.sql /seeds/dev.sql
COPY wyd-ops/scripts/db-init.sh /usr/local/bin/db-init.sh

# One-shot como usuário sem privilégio: o script só lê `/migrations`, `/seeds` e o
# binário. `HOME` aponta para `/tmp` porque libpq procura `~/.pgpass` e o uid 10001
# não tem home; nada é escrito fora de `/tmp`.
RUN useradd --system --uid 10001 --no-create-home wyd
USER wyd
ENV HOME=/tmp

ENTRYPOINT ["/bin/sh", "/usr/local/bin/db-init.sh"]
