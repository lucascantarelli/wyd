# Imagem do site de planejamento (MkDocs 2.0).
#
# Mora no `wyd-ops/` porque o `wyd-ops` é o dono das imagens (CI, imagem, deploy).
# Construída pelo CI no job `imagem-docs` de .github/workflows/ci.yml e consumida por docker-compose.yml.
# Dono da decisão: planejamento-1.0.0/wyd-ops/plano-imagem-e-compose-do-site.md
#
# Contexto de build é a raiz do repositório: o `preparar.py` lê `planejamento-1.0.0/` e
# o gate confere evidência em `AGENTS.md`, `crates/`, `.github/`, `.agents/` e scripts.
# Use a raiz como diretório de trabalho, não o diretório deste arquivo.
#
# Uso local (mesmo comando do CI):
#   docker build -f wyd-ops/wyd-docs.Dockerfile -t ghcr.io/lucascantarelli/wyd-docs:local .

# --- estágio 0: dependências e fontes para o gate --------------------------
# Alvo usado pelo serviço `gate` no Compose: contém ferramentas e fontes, sem montar o site.
# Índice multi-arquitetura fixado por digest; Dependabot Docker atualiza a referência.
FROM python:3.15-slim@sha256:08a4c22c92b79ec821a7ad49768480039ee5b7accac3955228e75366e30abc8e AS gate

WORKDIR /app

# Camada de dependência isolada: só é refeita quando requirements.txt muda.
COPY wyd-docs/requirements.txt wyd-docs/requirements.txt
RUN pip install --no-cache-dir --disable-pip-version-check -r wyd-docs/requirements.txt

# Fontes e evidência: `preparar.py` lê `planejamento-1.0.0/<sistema>/docs/`; o gate de
# lacunas confere citações em `AGENTS.md`, `crates/`, `.github/`, `.agents/` e scripts.
# O `.dockerignore` exclui só o que é grande e não é evidência (cliente e legado).
COPY . .

WORKDIR /app/wyd-docs

# --- estágio 1: build -------------------------------------------------------
# Reusa exatamente as dependências e fontes do alvo gate; montagem e build só ocorrem aqui.
FROM gate AS build

# Se o MkDocs reprovar o build, a imagem não é produzida.
RUN python preparar.py \
 && mkdocs build --dir .build/docs --output site \
 && rm -rf .build __pycache__

# --- estágio 2: runtime -----------------------------------------------------
# Só o site estático, sem pip, sem fontes e sem cache de build.
FROM python:3.15-slim@sha256:08a4c22c92b79ec821a7ad49768480039ee5b7accac3955228e75366e30abc8e

# A base pinada por digest ainda não traz os pacotes que o Debian já publicou com
# correção; o upgrade aplica o que existe no arquivo, e o scan de CVE do CI (action
# `imagem`, Trivy, HIGH/CRITICAL com correção) exige zero.
RUN apt-get update \
    && apt-get upgrade --yes \
    && rm -rf /var/lib/apt/lists/*

RUN useradd --system --uid 10001 --no-create-home site

COPY --from=build /app/wyd-docs/site /site

USER site
EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
  CMD python -c "import sys,urllib.request; sys.exit(0 if urllib.request.urlopen('http://127.0.0.1:8000/', timeout=2).status == 200 else 1)"

CMD ["python", "-m", "http.server", "8000", "--bind", "0.0.0.0", "--directory", "/site"]
