"""Fixtures do domínio `caminhos` do gate.

Cada dicionário é `caminho relativo -> conteúdo`: `arvore._repo` monta a árvore
em diretório temporário e nenhuma fixture depende do repositório real. Espelha
`wyd_ops/gate/checks/caminhos.py`.
"""

CAMINHOS_OK = {
    "AGENTS.md": ("# Regras\n\nO crate é `crates/wyd-teste/src/lib.rs`; o plano é `wyd-teste/lacunas.md`.\n"),
    "crates/wyd-teste/src/lib.rs": "",
    "planejamento-0.1.0/wyd-teste/lacunas.md": "**Estado:** aceito\n",
    "wyd-docs/docs/sistemas/wyd-teste/convencoes.md": "# Convenções\n",
    "wyd-docs/docs/sistemas/wyd-teste/pagina.md": (
        "# Página\n\n"
        "Código em `crates/wyd-teste/src/lib.rs`, plano em `wyd-teste/lacunas.md` e convenção em "
        "`wyd-teste/convencoes.md`.\n"
    ),
}


CAMINHOS_MORTO = {
    **CAMINHOS_OK,
    "wyd-docs/docs/sistemas/wyd-teste/pagina.md": (
        "# Página\n\nA migração vive em `crates/wyd-teste/src/migrate.rs`.\n"
    ),
}


CAMINHOS_IGNORADO = {
    # `crates/` precisa existir para a citação passar pelo filtro de árvore: sem ela, o
    # placeholder seria descartado pela raiz, não pela própria classe.
    "crates/wyd-teste/src/.gitkeep": "",
    "wyd-docs/docs/sistemas/wyd-teste/pagina.md": (
        "# Página\n\n"
        "Placeholder: `crates/wyd-teste/src/<nome>.rs`. Pasta: `crates/wyd-teste/src/`.\n\n"
        "Fora do repositório: `target/debug/wyd`, `deprecated/crates/velho/src/lib.rs`,\n"
        "`wyd-client/files/client/Item.bin`, `site/index.html` e `wyd-docs/.build/site/index.html`\n"
        "(diretório gerado pelo `docs build`, ignorado no git). Prosa: `foo/bar.md`.\n"
    ),
}


CAMINHOS_DECLARADO = {
    "crates/wyd-teste/src/.gitkeep": "",
    "wyd-docs/docs/sistemas/wyd-teste/pagina.md": (
        "# Página\n\n"
        "O arquivo `crates/wyd-teste/src/a.rs` está planejado.\n\n"
        "O arquivo `crates/wyd-teste/src/b.rs` está ausente.\n\n"
        "O arquivo `crates/wyd-teste/src/c.rs` não existe.\n"
    ),
}


CAMINHOS_DATA_FRASE = {
    "crates/wyd-teste/src/.gitkeep": "",
    "planejamento-0.1.0/wyd-db/pendencias-de-fechamento.md": "Medido em 2026-11-27.\n",
    "wyd-docs/docs/sistemas/wyd-teste/pagina.md": (
        "# Página\n\nEm 2026-11-20 o seed era `crates/wyd-teste/src/antigo.rs`.\n"
    ),
}


CAMINHOS_ISENTO = {
    **CAMINHOS_OK,
    "planejamento-0.1.0/wyd-db/pendencias-de-fechamento.md": "Medido em 2026-11-27.\n",
    "wyd-docs/docs/sistemas/wyd-teste/pagina.md": (
        "# Página\n\n"
        "O arquivo `crates/wyd-teste/src/futuro.rs` está planejado para a próxima leva.\n\n"
        "## Lote (2026-11-24)\n\n"
        "Naquele lote a série estava em `crates/wyd-teste/src/retirado.rs`.\n"
    ),
}
