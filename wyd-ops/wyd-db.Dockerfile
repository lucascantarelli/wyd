# Imagem one-shot do banco de desenvolvimento: provisiona papéis, aplica a série de
# migrations pelo runner real (`wyd-db migrate up`, com ledger) e carrega `seeds/dev.sql`.
# Não é imagem de produção: o seed é DEV-ONLY e a DSN usa o superusuário do container
# descartável do compose.
#
#   docker build -f wyd-ops/wyd-db.Dockerfile -t wyd/db-init:dev .

FROM rust:1.100-slim-bookworm@sha256:bb875b0f8ce726053e259034848c471840e96bfe591fd52556178ae9a05e6126 AS build
WORKDIR /src
COPY crates/wyd-db/Cargo.toml crates/wyd-db/Cargo.lock ./crates/wyd-db/
COPY crates/wyd-db/src ./crates/wyd-db/src
RUN cargo build --release --locked --manifest-path crates/wyd-db/Cargo.toml --bin wyd-db

FROM debian:bookworm-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e

# `psql` aplica o seed depois do runner; o cliente do Debian fala com o servidor 17.
RUN apt-get update \
    && apt-get upgrade --yes \
    && apt-get install --yes --no-install-recommends postgresql-client ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=build /src/crates/wyd-db/target/release/wyd-db /usr/local/bin/wyd-db
COPY crates/wyd-db/migrations /migrations
COPY crates/wyd-db/seeds/dev.sql /seeds/dev.sql
COPY wyd-ops/scripts/db-init.sh /usr/local/bin/db-init.sh

ENTRYPOINT ["/bin/sh", "/usr/local/bin/db-init.sh"]
