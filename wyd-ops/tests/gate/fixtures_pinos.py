"""Fixtures do domínio `pinos` do gate.

Cada dicionário é `caminho relativo -> conteúdo`: `arvore._repo` monta a árvore
em diretório temporário e nenhuma fixture depende do repositório real. Espelha
`wyd_ops/gate/checks/pinos.py`.
"""

PINOS_OK = {
    ".github/workflows/ci.yml": """name: CI

on: [push]

jobs:
  pinos:
    name: política de pin
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
        with:
          persist-credentials: false
      - uses: ./.github/actions/docs-check
      - name: actionlint
        run: |
          docker run --rm \\
            rhysd/actionlint:1.7.12@sha256:b1934ee5f1c509618f2508e6eb47ee0d3520686341fec936f3b79331f9315667
""",
    ".github/actions/docs-check/action.yml": """name: docs-check
description: fixture do gate

runs:
  using: composite
  steps: []
""",
    "wyd-ops/wyd-docs.Dockerfile": (
        "FROM python:3.15-slim@sha256:08a4c22c92b79ec821a7ad49768480039ee5b7accac3955228e75366e30abc8e AS gate\n"
        "FROM gate AS build\n"
    ),
    "docker-compose.yml": """services:
  docs:
    image: ghcr.io/exemplo/wyd-docs:latest
  db:
    image: postgres:17@sha256:b1934ee5f1c509618f2508e6eb47ee0d3520686341fec936f3b79331f9315667
""",
}


PINOS_ACTION_POR_TAG = {
    **PINOS_OK,
    ".github/workflows/ci.yml": PINOS_OK[".github/workflows/ci.yml"].replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1", "actions/checkout@v4"
    ),
}


PINOS_IMAGEM_SEM_DIGEST = {
    **PINOS_OK,
    "wyd-ops/wyd-docs.Dockerfile": "FROM python:3.15-slim AS gate\nFROM gate AS build\n",
}


PINOS_WORKFLOW_SEM_DIGEST = {
    **PINOS_OK,
    ".github/workflows/ci.yml": PINOS_OK[".github/workflows/ci.yml"].replace(
        "rhysd/actionlint:1.7.12@sha256:b1934ee5f1c509618f2508e6eb47ee0d3520686341fec936f3b79331f9315667",
        "rhysd/actionlint:1.7.12",
    ),
}


PINOS_IMAGEM_INLINE = {
    **PINOS_OK,
    ".github/workflows/ci.yml": """name: CI

on: [push]

jobs:
  pinos:
    name: política de pin
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
      - name: actionlint
        run: docker run --rm rhysd/actionlint:1.7.12
""",
}


PINOS_IMAGEM_COM_PORTA = {
    **PINOS_OK,
    ".github/workflows/ci.yml": PINOS_OK[".github/workflows/ci.yml"].replace(
        "rhysd/actionlint:1.7.12@sha256:b1934ee5f1c509618f2508e6eb47ee0d3520686341fec936f3b79331f9315667",
        "registro:5000/acoes/actionlint:1.7.12",
    ),
}


PINOS_RUN_QUE_NAO_PUXA = {
    **PINOS_OK,
    ".github/workflows/ci.yml": """name: CI

on: [push]

jobs:
  imagens:
    name: publicar imagem
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
      - name: publicar
        run: |
          docker buildx build --push \\
            -t ghcr.io/exemplo/wyd-docs:teste .
      - name: conferir a tag publicada
        run: |
          echo comparando \\
            ghcr.io/exemplo/app:1.2.3
""",
}
