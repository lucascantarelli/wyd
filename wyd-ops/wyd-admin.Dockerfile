# Imagem do `wyd-admin`: sondas, autenticação de serviço, moderação e persistência
# em PostgreSQL. O binário exige `WYD_DB_URL_ADMIN` no boot; a fumaça do CI sobe
# um PG 17 e provisiona o papel `wyd_admin` antes de rodar o container.
#
#   docker build -f wyd-ops/wyd-admin.Dockerfile -t wyd/admin:dev .

FROM rust:1.100-slim-bookworm@sha256:e7e97f5b70b6b2ddad4aa07a235d2cf56863618ea254483aebf9e93fbac6f3bc AS build
WORKDIR /src
# Workspace único da raiz (`ADR-OPS-0001`): contexto inteiro, um `Cargo.lock` só.
COPY . .
# Cache do BuildKit só para download: `registry` e `git` sobrevivem ao rebuild; o
# `target` fica na camada, porque escrever o build nele custou +61 s na medição de
# 2026-12-09. O binário é copiado dentro do RUN antes do estágio de runtime.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    cargo build --release --locked -p wyd-admin \
 && cp /src/target/release/wyd-admin /usr/local/bin/wyd-admin

FROM debian:bookworm-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e AS runtime

# A base pinada por digest ainda não traz os pacotes que o Debian já publicou com
# correção; o upgrade aplica o que existe no arquivo, e o scan de CVE do CI (action
# `imagem`, Trivy, HIGH/CRITICAL com correção) exige zero. `ca-certificates` é
# necessário para o `reqwest`/rustls construir o cliente do controle; sem o bundle,
# com destinos configurados, o gateway encerra no boot.
#
# O estágio se chama `runtime` porque o CI o exclui do cache de camada: camada
# cacheada mantém o `apt-get update` no índice antigo e a correção nunca entra na
# imagem (medido em 2026-12-09 com `libc6` e `util-linux`).
RUN apt-get update \
    && apt-get install --yes --no-install-recommends ca-certificates \
    && apt-get upgrade --yes \
    && rm -rf /var/lib/apt/lists/*

RUN useradd --system --uid 10001 --no-create-home wyd
COPY --from=build /usr/local/bin/wyd-admin /usr/local/bin/wyd-admin
USER wyd
ENV WYD_GATEWAY_BIND=0.0.0.0:7600
EXPOSE 7600
HEALTHCHECK --interval=10s --timeout=3s --start-period=5s --retries=3 \
    CMD ["/usr/local/bin/wyd-admin", "--health"]
ENTRYPOINT ["/usr/local/bin/wyd-admin"]
