"""Fixtures do domínio `issues` do gate.

Cada dicionário é `caminho relativo -> conteúdo`: `arvore._repo` monta a árvore
em diretório temporário e nenhuma fixture depende do repositório real. Espelha
`wyd_ops/gate/checks/issues.py`.
"""

INVENTARIO = {
    "planejamento-0.1.0/wyd-ops/docs/github-mapping.md": """# GitHub

## 7. Inventário

| Sistema | Páginas | Total |
|---|---:|---:|
| `wyd-db` | 1 | 40 |
| `wyd-admin` | 1 | 10 |
| `wyd-ops` | 1 | 6 |
| `wyd-client` | 1 | 4 |

## 8. Fim
""",
    "planejamento-0.1.0/status-planejamento.md": """# Status

## 3. Inventário

O status tem **60 páginas de issue** e **70 issues** no GitHub (40 `WYDDB`, 10 fatias, 10 lacunas e 10 `ADM`).
""",
    "planejamento-0.1.0/wyd-db/wyd-db-0.1.0.md": """# wyd-db

40 fatias no inventário.
""",
    "planejamento-0.1.0/wyd-admin/wyd-admin-0.1.0.md": """# wyd-admin

10 páginas de issue no inventário.
""",
    "planejamento-0.1.0/wyd-ops/wyd-ops-0.1.0.md": """# wyd-ops

6 fatias no inventário.
""",
    "planejamento-0.1.0/wyd-client/wyd-client-0.1.0.md": """# wyd-client

4 fatias no inventário.
""",
}


INVENTARIO_DASHBOARD_DIVERGENTE = {
    **INVENTARIO,
    "planejamento-0.1.0/wyd-db/wyd-db-0.1.0.md": """# wyd-db

41 fatias no inventário.
""",
}


INVENTARIO_STATUS_DIVERGENTE = {
    **INVENTARIO,
    "planejamento-0.1.0/status-planejamento.md": """# Status

## 3. Inventário

O status tem **61 páginas de issue**.
""",
}


INVENTARIO_SEM_PUBLICACAO = {
    **INVENTARIO,
    "planejamento-0.1.0/wyd-client/wyd-client-0.1.0.md": """# wyd-client

Dashboard sem contagem de issues.
""",
}


INVENTARIO_DECLARA_SEM_CONTAGEM = {
    **INVENTARIO_SEM_PUBLICACAO,
    "planejamento-0.1.0/wyd-client/wyd-client-0.1.0.md": """# wyd-client

Este dashboard não publica contagem de issues; o inventário §7 é a fonte.
""",
}
