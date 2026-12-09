# Imagem do `wyd-server` (esqueleto de 2026-11-26). Constrói só o binário do crate, a partir do
# workspace único da raiz (`ADR-OPS-0001`): um `Cargo.toml` e um `Cargo.lock` para todos os crates.
#
# Este binário sobe as sondas `/health`, `/ready` e `/serv00.htm` de um processo de canal;
# a identidade vem de `WYD_SERVER_CHANNEL`/`WYD_SERVER_GROUP_ID`. O login CPSock da etapa 0 do
# `EPROD` também está no processo, mas escuta loopback por padrão (`127.0.0.1:8281`): dentro do
# container ele precisa de `WYD_SERVER_CPSOCK_BIND=0.0.0.0:8281`. `EXPOSE 7100` continua sendo só
# a sonda; seleção e mundo ainda não existem.
#
#   docker build -f wyd-ops/wyd-server.Dockerfile -t wyd/server:dev .

FROM rust:1.100-slim-bookworm@sha256:e7e97f5b70b6b2ddad4aa07a235d2cf56863618ea254483aebf9e93fbac6f3bc AS build
WORKDIR /src
# O workspace da raiz lista todos os membros: o build precisa do `Cargo.toml`/`Cargo.lock`
# da raiz e do manifesto de cada membro, então o contexto inteiro entra (o `.dockerignore`
# mantém `target/`, `node_modules`, o cliente e o legado fora).
COPY . .
# Cache do BuildKit só para download: `registry` e `git` sobrevivem ao rebuild; o
# `target` fica na camada, porque escrever o build nele custou +61 s na medição de
# 2026-12-09. O binário é copiado dentro do RUN antes do estágio de runtime.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    cargo build --release --locked -p wyd-server \
 && cp /src/target/release/wyd-server /usr/local/bin/wyd-server

FROM debian:bookworm-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e AS runtime

# A base pinada por digest ainda não traz os pacotes que o Debian já publicou com
# correção; o upgrade aplica o que existe no arquivo, e o scan de CVE do CI (action
# `imagem`, Trivy, HIGH/CRITICAL com correção) exige zero.
#
# O estágio se chama `runtime` porque o CI o exclui do cache de camada: camada
# cacheada mantém o `apt-get update` no índice antigo e a correção nunca entra na
# imagem (medido em 2026-12-09 com `libc6` e `util-linux`).
RUN apt-get update \
    && apt-get upgrade --yes \
    && rm -rf /var/lib/apt/lists/*

RUN useradd --system --uid 10001 --no-create-home wyd
COPY --from=build /usr/local/bin/wyd-server /usr/local/bin/wyd-server
USER wyd
ENV WYD_SERVER_HEALTH_BIND=0.0.0.0:7100
EXPOSE 7100
HEALTHCHECK --interval=10s --timeout=3s --start-period=5s --retries=3 \
    CMD ["/usr/local/bin/wyd-server", "--health"]
ENTRYPOINT ["/usr/local/bin/wyd-server"]
