# Imagem do site (Zensical 0.1).
#
# Mora no `wyd-ops/` porque o `wyd-ops` é o dono das imagens (CI, imagem, deploy).
# Construída pelo CI no job `imagem-docs` de .github/workflows/ci.yml e consumida por docker-compose.yml.
# Dono da decisão: planejamento-0.1.0/wyd-ops/plano-imagem-e-compose-do-site.md
#
# Contexto de build é a raiz do repositório: o gate confere evidência em `AGENTS.md`,
# `crates/`, `.github/`, `.agents/` e scripts, e a montagem publica apenas as páginas de
# `wyd-docs/docs/`; `planejamento-0.1.0/` é fonte de evidência, não é publicado.
# Use a raiz como diretório de trabalho, não o diretório deste arquivo.
#
# Uso local (mesmo comando do CI):
#   docker build -f wyd-ops/wyd-docs.Dockerfile -t ghcr.io/lucascantarelli/wyd-docs:local .

# --- estágio 0: dependências e fontes para o gate --------------------------
# Alvo usado pelo serviço `gate` no Compose: contém ferramentas e fontes, sem montar o site.
# Índice multi-arquitetura fixado por digest; Dependabot Docker atualiza a referência.
FROM python:3.15-slim@sha256:08a4c22c92b79ec821a7ad49768480039ee5b7accac3955228e75366e30abc8e AS gate

ENV PIP_DISABLE_PIP_VERSION_CHECK=1 \
    UV_LINK_MODE=copy

WORKDIR /app

# O uv entra por pip com versão fixa: não há action nem imagem extra, e o
# `uv.lock` de `wyd-ops/` é a única fonte de versões.
RUN pip install --no-cache-dir "uv==0.11.26"

# Dependências antes das fontes: esta camada só é refeita quando `pyproject.toml`,
# o `uv.lock` ou o README mudam, não a cada arquivo editado na árvore.
# `--no-install-project` resolve o ambiente sem `src/`, que ainda não foi copiado;
# o sync final instala só o pacote. Cache do uv em `/root/.cache/uv` sobrevive à
# camada, então o segundo sync não baixa nada.
COPY wyd-ops/pyproject.toml wyd-ops/uv.lock wyd-ops/README.md ./wyd-ops/
WORKDIR /app/wyd-ops
# Cache do uv em BuildKit: o download de wheel não se repete quando só o código muda.
RUN --mount=type=cache,target=/root/.cache/uv uv sync --frozen --no-install-project

# Fontes e evidência: o gate de lacunas confere citações em `AGENTS.md`, `crates/`,
# `.github/`, `.agents/` e scripts. O `.dockerignore` exclui só o que é grande e não
# é evidência (cliente e legado) e todo `.venv/`, que não sobrescreve o ambiente acima.
WORKDIR /app
COPY . .

WORKDIR /app/wyd-ops
RUN --mount=type=cache,target=/root/.cache/uv uv sync --frozen

# --- estágio 1: build -------------------------------------------------------
# Reusa exatamente as dependências e fontes do alvo gate; montagem e build só ocorrem aqui.
FROM gate AS build

# Se o Zensical reprovar o build (strict: link ou âncora), a imagem não é produzida.
# O site tem projeto uv próprio (`wyd-docs/pyproject.toml` + `uv.lock`); o antigo
# comando `wyd-ops docs build` foi removido com o gate de domínios.
WORKDIR /app/wyd-docs
RUN --mount=type=cache,target=/root/.cache/uv uv sync --frozen
RUN uv run --frozen zensical build --clean --strict \
 && rm -rf /app/wyd-docs/.build

# --- estágio 2: runtime -----------------------------------------------------
# Só o site estático, sem pip, sem fontes e sem cache de build.
FROM python:3.15-slim@sha256:08a4c22c92b79ec821a7ad49768480039ee5b7accac3955228e75366e30abc8e AS runtime

# A base pinada por digest ainda não traz os pacotes que o Debian já publicou com
# correção; o dist-upgrade aplica o que existe no arquivo (inclusive dependências
# novas, como libssl3t64 corrigido), e o scan de CVE do CI (action `imagem`,
# Trivy, HIGH/CRITICAL com correção) exige zero.
#
# O estágio se chama `runtime` porque o CI o exclui do cache de camada
# (`sem-cache-estagio`): com a camada cacheada, o `apt-get update` lê o índice de
# dias atrás e a correção publicada depois nunca chega à imagem — medido em
# 2026-12-09, `libc6` 2.41-12+deb13u5 com `u6` disponível. Sem cache neste
# estágio, o upgrade lê o arquivo de hoje em cada build; o build continua quente.
RUN apt-get update \
    && apt-get dist-upgrade --yes \
    && rm -rf /var/lib/apt/lists/*

RUN useradd --system --uid 10001 --no-create-home site

COPY --from=build /app/wyd-docs/site /site

USER site
EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
  CMD python -c "import sys,urllib.request; sys.exit(0 if urllib.request.urlopen('http://127.0.0.1:8000/', timeout=2).status == 200 else 1)"

CMD ["python", "-m", "http.server", "8000", "--bind", "0.0.0.0", "--directory", "/site"]
