# Imagem do `wyd-admin`: sondas, autenticação de serviço, moderação e persistência
# em PostgreSQL. O binário exige `WYD_DB_URL_ADMIN` no boot; a fumaça do CI sobe
# um PG 17 e provisiona o papel `wyd_admin` antes de rodar o container.
#
#   docker build -f wyd-ops/wyd-admin.Dockerfile -t wyd/admin:dev .

FROM rust:1.100-slim-bookworm@sha256:e7e97f5b70b6b2ddad4aa07a235d2cf56863618ea254483aebf9e93fbac6f3bc AS build
WORKDIR /src
# Workspace único da raiz (`ADR-OPS-0001`): um `Cargo.toml`, um `Cargo.lock`. O build tem
# duas camadas de propósito, para a compilação das dependências sobreviver a cada commit:
#   1. manifesto, lock, toolchain, flags e um esqueleto de alvos vazio;
#   2. código real.
# A camada 1 compila o grafo externo uma vez; um commit novo só recompila os crates do
# workspace. Sem ela, `COPY . .` invalidava a compilação inteira a cada commit.
#
# Medição de 2026-12-09 (job `wyd-admin`): 204 s e 159 unidades compiladas antes; 79 s num
# commit sem mudança de fonte (0 unidade) e 152 s num commit que mexe em `wyd-core` (2
# unidades). As camadas `CACHED` subiram de 1 para 16–19.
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
# projeto entra nesta camada.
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
    mkdir -p crates/wyd-server/src/bin/ecap; \
    printf 'fn main() {}\n' > crates/wyd-server/src/bin/ecap/main.rs; \
    printf 'fn main() {}\n' > crates/wyd-server/src/bin/peer-a1.rs; \
    printf 'fn main() {}\n' > crates/wyd-launcher-ui/build.rs
# Cache do BuildKit só para download: `registry` e `git` sobrevivem ao rebuild; o
# `target` fica na camada (escrever o build nele custou +61 s na medição de 2026-12-09).
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    cargo build --release --locked -p wyd-admin
# Código real. As dependências já estão em `target/release`; o binário é copiado dentro do
# RUN antes do estágio de runtime.
COPY . .
# `COPY` preserva o mtime do arquivo, e o esqueleto da camada 1 foi escrito depois dos fontes
# do repositório: sem este `touch`, o Cargo considera o alvo falso atualizado e entrega o
# binário vazio (medido em 2026-12-09 — a fumaça HTTP pegou). O `touch` só marca os fontes;
# as dependências externas continuam na camada 1.
RUN find crates wyd-client/tools -name '*.rs' -exec touch {} +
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
