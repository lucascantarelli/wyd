# Imagem one-shot do banco: cria os papéis do provisionamento e aplica a série de migrations
# pelo runner real do `wyd-db` (ledger com checksum). Não roda servidor, não monta site e não
# compila nada além do binário `wyd-db`: o único produto desta imagem é a migração do banco.
# O seed de desenvolvimento é opcional (`WYD_DB_SEED=1`) e não entra no caminho padrão.
#
#   docker build -f wyd-ops/wyd-db.Dockerfile -t wyd/db-init:dev .

FROM rust:1.100-slim-bookworm@sha256:e7e97f5b70b6b2ddad4aa07a235d2cf56863618ea254483aebf9e93fbac6f3bc AS build
WORKDIR /src
# Imagem `:dev`: sem otimização e sem debug, porque o binário só aplica migrations e o
# tempo de build é o que importa. O `release` do `Cargo.toml` do workspace continua valendo
# para as imagens de produção, que não usam este arquivo.
ENV CARGO_PROFILE_RELEASE_OPT_LEVEL=0 \
    CARGO_PROFILE_RELEASE_DEBUG=0 \
    CARGO_PROFILE_RELEASE_LTO=off \
    CARGO_PROFILE_RELEASE_CODEGEN_UNITS=256 \
    CARGO_PROFILE_RELEASE_STRIP=true
# O workspace da raiz lista todos os membros, então o build precisa do `Cargo.toml` da raiz,
# do `Cargo.lock` e do manifesto de cada membro. Duas camadas:
#   1. manifesto, lock, toolchain e um esqueleto de alvos vazio;
#   2. código real.
# A camada 1 compila o grafo externo uma vez; mudar `db-init.sh` não recompila mais nada.
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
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
# projeto entra nesta camada. O binário do `wyd-db` mora em `src/bin/wyd-db/main.rs` (com
# `cli.rs` e `provisionar.rs` ao lado): a descoberta automática do Cargo usa o diretório, e
# um `src/bin/wyd-db.rs` junto dele colide com `found duplicate binary name wyd-db`.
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
    mkdir -p crates/wyd-db/src/bin/wyd-db; \
    printf 'fn main() {}\n' > crates/wyd-db/src/bin/wyd-db/main.rs; \
    mkdir -p crates/wyd-server/src/bin/ecap; \
    printf 'fn main() {}\n' > crates/wyd-server/src/bin/ecap/main.rs; \
    printf 'fn main() {}\n' > crates/wyd-server/src/bin/peer-a1.rs; \
    printf 'fn main() {}\n' > crates/wyd-launcher-ui/build.rs; \
    for teste in crates/wyd-db/tests/contrato.rs \
                 crates/wyd-db/tests/guarda.rs \
                 crates/wyd-db/tests/provision.rs \
                 crates/wyd-db/tests/reversibilidade.rs \
                 crates/wyd-db/tests/runner.rs \
                 crates/wyd-db/tests/sistema.rs \
                 crates/wyd-db/tests/unidade.rs; do \
      mkdir -p "$(dirname "$teste")"; printf '\n' > "$teste"; \
    done
# Cache do BuildKit para downloads e artefatos: `registry`, `git` e `target` sobrevivem ao
# rebuild. O binário é copiado dentro do RUN antes do estágio terminar; a montagem evita
# recompilar todo o grafo a cada mudança de fonte.
RUN --mount=type=cache,target=/src/target,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    cargo build --release --locked -p wyd-db --bin wyd-db
# Código real. As dependências já estão em `target/release`.
COPY . .
# `COPY` preserva o mtime do arquivo, e o esqueleto da camada 1 foi escrito depois dos fontes
# do repositório: sem este `touch`, o Cargo considera o alvo falso atualizado e entrega o
# binário vazio (medido em 2026-12-09 no `wyd-server`).
RUN find crates wyd-client/tools -name '*.rs' -exec touch {} +
RUN --mount=type=cache,target=/src/target,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    cargo build --release --locked -p wyd-db --bin wyd-db \
 && cp /src/target/release/wyd-db /usr/local/bin/wyd-db

FROM debian:bookworm-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e AS runtime

# `psql` é o único cliente de que o script precisa (senha dos papéis e `seeds/` opcional).
# O cliente do Debian fala com o servidor 17.
#
# O estágio se chama `runtime` porque o CI o exclui do cache de camada: camada cacheada
# mantém o `apt-get update` no índice antigo e a correção nunca entra na imagem (medido em
# 2026-12-09 com `libc6` e `util-linux`).
RUN apt-get update \
    && apt-get upgrade --yes \
    && apt-get install --yes --no-install-recommends postgresql-client ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=build /usr/local/bin/wyd-db /usr/local/bin/wyd-db
COPY crates/wyd-db/migrations /migrations
COPY crates/wyd-db/seeds /seeds
COPY wyd-ops/scripts/db-init.sh /usr/local/bin/db-init.sh

# One-shot como usuário sem privilégio: o script só lê `/migrations`, `/seeds` e o
# binário. `HOME` aponta para `/tmp` porque libpq procura `~/.pgpass` e o uid 10001 não tem
# home; nada é escrito fora de `/tmp`.
RUN useradd --system --uid 10001 --no-create-home wyd
USER wyd
ENV HOME=/tmp

ENTRYPOINT ["/bin/sh", "/usr/local/bin/db-init.sh"]
