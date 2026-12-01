"""Fixtures do domínio `workflows` do gate.

Cada dicionário é `caminho relativo -> conteúdo`: `arvore._repo` monta a árvore
em diretório temporário e nenhuma fixture depende do repositório real. Espelha
`wyd_ops/gate/checks/workflows.py`.
"""

WORKFLOWS_CI = """name: CI

on: [push]

jobs:
  gate-code:
    name: gate-code
    runs-on: ubuntu-latest
    steps: []
  verificar:
    name: gate-docs
    runs-on: ubuntu-latest
    steps: []
  notificar:
    name: notificar resultado
    runs-on: ubuntu-latest
    steps: []
"""


WORKFLOWS_PAGINAS = """name: Pages

on: [push]

jobs:
  publicar:
    name: publicar no GitHub Pages
    runs-on: ubuntu-latest
    steps: []
"""


WORKFLOWS_OK = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    ".github/workflows/pages.yml": WORKFLOWS_PAGINAS,
    "planejamento-1.0.0/wyd-teste/pagina.md": """# Página

O workflow `.github/workflows/ci.yml` roda o job `gate-code` e o check `gate-docs`.

O workflow `pages.yml` publica o site.
""",
}


WORKFLOWS_ARQUIVO_INEXISTENTE = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    "planejamento-1.0.0/wyd-teste/pagina.md": """# Página

O workflow `.github/workflows/security.yml` roda o audit.
""",
}


WORKFLOWS_NOME_INEXISTENTE = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    "planejamento-1.0.0/wyd-teste/pagina.md": """# Página

O workflow `code.yml` concentrava fmt, clippy e teste.
""",
}


WORKFLOWS_NOME_SEM_CONTEXTO = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    "planejamento-1.0.0/wyd-teste/pagina.md": """# Página

A cobertura sai do `ci.yml` e o `fmt` também roda no `ci.yml`.
""",
}


WORKFLOWS_REMOVIDO_SEM_CONTEXTO = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    "planejamento-1.0.0/wyd-teste/pagina.md": """# Página

O antigo `code.yml` usava `rustup component add`.
""",
}


WORKFLOWS_HISTORICO = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    "planejamento-1.0.0/wyd-teste/pagina.md": """# Página

## 2. Decisão (2026-11-26)

O workflow `security.yml` foi removido na centralização.
""",
}


WORKFLOWS_SECAO_DATADA = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    "planejamento-1.0.0/wyd-teste/pagina.md": """# Página

## 2. Decisão (2026-11-26)

O workflow `security.yml` roda o audit.
""",
}


WORKFLOWS_JOB_INEXISTENTE = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    "planejamento-1.0.0/wyd-teste/pagina.md": """# Página

O job `gate-imagens` publica a imagem do site.
""",
}


WORKFLOWS_FORA_DE_ESCOPO = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    ".github/dependabot.yml": "version: 2\n",
    "docker-compose.yml": "services: {}\n",
    "planejamento-1.0.0/wyd-teste/pagina.md": """# Página

O site não tem `mkdocs.yml` nem `.pre-commit-config.yaml`.

O `code.yml` aparece aqui só como nome de arquivo.

O `mkdocs.yml` é caminho planejado e o `compose.yaml` também.

O workflow de imagem lê o `docker-compose.yml` e o `dependabot.yml` cuida das atualizações.
""",
}


TOOLCHAIN_CANAL = """[toolchain]
channel = "1.100.1"
components = ["rustfmt", "clippy"]
profile = "minimal"
"""


SETUP_RUST_IGUAL = """name: setup-rust
description: Instala a toolchain padrão (ou a informada).

inputs:
  crate:
    description: Crate cujo target será cacheado.
    required: true
  toolchain:
    description: Toolchain Rust; o padrão acompanha rust-toolchain.toml.
    required: false
    default: "1.100.1"

runs:
  using: composite
  steps: []
"""


TESTES_RUST_IGUAL = """name: testes-rust
description: Toolchain pinada, lint e testes de um crate.

inputs:
  crate:
    description: Crate sob crates/.
    required: true
  toolchain:
    description: Toolchain; o padrão acompanha rust-toolchain.toml.
    required: false
    default: "1.100.1"

runs:
  using: composite
  steps: []
"""


SETUP_RUST_DIVERGENTE = SETUP_RUST_IGUAL.replace('default: "1.100.1"', 'default: "1.100.0"')


WORKFLOWS_TOOLCHAIN_IGUAL = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    ".github/actions/setup-rust/action.yml": SETUP_RUST_IGUAL,
    ".github/actions/testes-rust/action.yml": TESTES_RUST_IGUAL,
    "rust-toolchain.toml": TOOLCHAIN_CANAL,
    "planejamento-1.0.0/wyd-teste/pagina.md": "# Página\n\nSem citação de workflow.\n",
}


WORKFLOWS_TOOLCHAIN_DIVERGENTE = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    ".github/actions/setup-rust/action.yml": SETUP_RUST_DIVERGENTE,
    ".github/actions/testes-rust/action.yml": TESTES_RUST_IGUAL,
    "rust-toolchain.toml": TOOLCHAIN_CANAL,
    "planejamento-1.0.0/wyd-teste/pagina.md": "# Página\n\nSem citação de workflow.\n",
}
