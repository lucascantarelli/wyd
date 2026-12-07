"""Fixtures do domínio `capacidades` do gate.

Cada dicionário é `caminho relativo -> conteúdo`: `arvore._repo` monta a árvore
em diretório temporário e nenhuma fixture depende do repositório real. Espelha
`wyd_ops/gate/checks/capacidades.py`.
"""

CAPACIDADES_DONO = """# Matriz de capacidades

**Estado:** aceito (2026-11-27).

## 7. Censo e dívida

**Medido em 2026-11-27**, com a fonte de cada linha:

| Medida | Número | Fonte |
|---|---:|---|
| capacidades na matriz | **39** | §2–§6 |
| cobertas por teste executado | **20** | `sistema_pg`, `runner_pg`, `contrato_migrations` |
| alvos | **7** | `../index.md` §2 |
"""


CAPACIDADES_OK = {
    "planejamento-0.1.0/wyd-db/specs/regras/capacidades.md": CAPACIDADES_DONO,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

A matriz está **20 de 39** capacidades cobertas.

As **19 de 39** capacidades sem execução seguem abertas.
""",
}


CAPACIDADES_VELHO = {
    **CAPACIDADES_OK,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

A matriz está **14 de 39** capacidades cobertas.
""",
}


CAPACIDADES_HISTORICO = {
    **CAPACIDADES_OK,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

## 2. Medição de 2026-11-24

A matriz estava em **13 de 39** cobertas.
""",
}


CAPACIDADES_PLANEJADO = {
    **CAPACIDADES_OK,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

A cobertura vai de **20 a 22 de 39** se os dois passarem.
""",
}


CAPACIDADES_MEDIDA_NOVA = {
    "planejamento-0.1.0/wyd-db/specs/regras/capacidades.md": CAPACIDADES_DONO.replace(
        "| **20** | `sistema_pg`", "| **21** | `sistema_pg`"
    ),
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

A matriz está **21 de 39** capacidades cobertas.
""",
}


CAPACIDADES_SEM_DONO = {
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

A matriz está **20 de 39** capacidades cobertas.
""",
}


CAPACIDADES_TOTAL_OK = {
    **CAPACIDADES_OK,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

As **39 capacidades** da matriz têm requisito nomeado.
""",
}


CAPACIDADES_TOTAL_VELHO = {
    **CAPACIDADES_OK,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

As **38 capacidades** da matriz têm requisito nomeado.
""",
}


CAPACIDADES_SEM_EXECUCAO_VELHO = {
    **CAPACIDADES_OK,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

**18 capacidades sem execução** seguem abertas.
""",
}


CAPACIDADES_RECORTE = {
    **CAPACIDADES_OK,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

As **11 capacidades** governadas por gate passaram a citar `RNF-DB-008`.
""",
}


CAPACIDADES_SECAO_HERDADA = {
    **CAPACIDADES_OK,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

## 2. Lote de 2026-11-24

### 2.1 Detalhe do lote

A matriz tinha **23 capacidades**.
""",
}


CAPACIDADES_RECORTE_CAP = {
    **CAPACIDADES_OK,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

O alvo: **27 capacidades que só existem contra PostgreSQL 17 real**.

Já rodaram **20 capacidades** (`CAP-24`–`CAP-37`).
""",
}


CAPACIDADES_DATA_NA_LINHA = {
    **CAPACIDADES_OK,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

A matriz nasceu em 2026-11-24 com **23 capacidades** e nenhuma coberta.
""",
}


CAPACIDADES_DATA_NAO_QUALIFICA = {
    **CAPACIDADES_OK,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

Em 2026-11-24 a matriz tinha **23** capacidades. Hoje ela tem **38 capacidades**.
""",
}
