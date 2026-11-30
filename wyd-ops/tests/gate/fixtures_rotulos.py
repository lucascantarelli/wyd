"""Fixtures do domínio `rotulos` do gate.

Cada dicionário é `caminho relativo -> conteúdo`: `arvore._repo` monta a árvore
em diretório temporário e nenhuma fixture depende do repositório real. Espelha
`wyd_ops/gate/checks/rotulos.py`.
"""

from wyd_ops.pr.metadata import Area

ROTULOS_AREAS = (
    Area("area/produto", "111111", "pasta de produto", ("produto/",)),
    Area("area/ops", "222222", "operação", ("ops/",)),
    Area("area/db", "333333", "um crate", ("crates/wyd-db/",)),
)

ROTULOS_COBERTOS = {
    "produto/a.md": "# a\n",
    "ops/b.md": "# b\n",
    "deprecated/c.md": "# c\n",
    "crates/wyd-db/src/lib.rs": "",
}

ROTULOS_PASTA_NOVA = {
    "produto/a.md": "# a\n",
    "ops/b.md": "# b\n",
    "nova/c.md": "# c\n",
    "crates/wyd-db/src/lib.rs": "",
}

ROTULOS_PREFIXO_MORTO = {
    "produto/a.md": "# a\n",
    "crates/wyd-db/src/lib.rs": "",
}

ROTULOS_CRATE_NOVO = {
    **ROTULOS_COBERTOS,
    "crates/wyd-novo/src/lib.rs": "",
}
