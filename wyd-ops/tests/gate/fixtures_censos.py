"""Fixtures do domínio `censos` do gate.

Cada dicionário é `caminho relativo -> conteúdo`: `arvore._repo` monta a árvore
em diretório temporário e nenhuma fixture depende do repositório real. Espelha
`wyd_ops/gate/checks/censos.py`.
"""

CENSO_OK = {
    "wyd-docs/docs/sistemas/wyd-db/a.md": """# A

**Estado:** proposto
""",
    "planejamento-0.1.0/wyd-db/src/b.md": """# B

**Estado:** aceito
""",
    "planejamento-0.1.0/wyd-db/migrations/0001_bootstrap.md": """# Migration

**Estado:** proposto
""",
    "planejamento-0.1.0/wyd-db/specs/t.md": """# Teste

**Estado:** aceito
""",
    "planejamento-0.1.0/wyd-db/docs/specs/rastreabilidade.md": """# Rastreabilidade

## 2. Requisitos

| Requisito | História | Ator | Estado | Teste | Issue | Entrega | Nota |
|---|---|---|---|---|---|---|---|
| `RF-DB-001` | login | ator | ok | `P` | — | onda 1 | nota |
""",
    "planejamento-0.1.0/wyd-db/pendencias-de-fechamento.md": """# Pendências

| ID | Situação |
|---|---|
| `Q-BLK-01` | aberta |
""",
}


CENSO_ATOS = {
    **CENSO_OK,
    "planejamento-0.1.0/wyd-db/pendencias-de-fechamento.md": """# Pendências

| ID | Situação |
|---|---|
| `Q-BLK-01` | aberta |

Medido em 2026-11-27.
""",
}


CENSO_ATOS_VELHO = {
    **CENSO_ATOS,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

O sistema tem **3** atos pendentes.
""",
}


CENSO_ATOS_CORRETO = {
    **CENSO_ATOS,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

O sistema tem **2** atos pendentes.
""",
}


CENSO_ATOS_VELHO_ABAIXO_METADE = {
    **CENSO_ATOS,
    "wyd-docs/docs/sistemas/wyd-db/c.md": """# C

**Estado:** proposto
""",
    "wyd-docs/docs/sistemas/wyd-db/d.md": """# D

**Estado:** proposto
""",
    "wyd-docs/docs/sistemas/wyd-db/e.md": """# E

**Estado:** proposto
""",
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

O sistema tem **2** atos pendentes.
""",
}


CENSO_ATOS_LEVA_12 = {
    **CENSO_ATOS,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

A leva de `docs/` tem **12** atos pendentes.
""",
}


CENSO_ATOS_LEVA_DISTANTE = {
    **CENSO_ATOS,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

A leva de `docs/` foi fechada e o sistema tem **12** atos pendentes.
""",
}


CENSO_ATOS_TOTAL_DOZE = {
    **CENSO_ATOS,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

O sistema tem **12** atos pendentes.
""",
}


CENSO_ATOS_TEXTO_CORRIDO = {
    **CENSO_ATOS,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

O sistema tem 3 atos pendentes.
""",
}


CENSO_ATOS_NEGRITO_FRASE = {
    **CENSO_ATOS,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

O sistema tem **3 atos** pendentes.
""",
}


CENSO_ATOS_TEXTO_CORRIDO_DATADO = {
    **CENSO_ATOS,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

## Lote (2026-11-24)

O sistema tinha 3 atos pendentes.
""",
}


CENSO_ATOS_DATADO = {
    **CENSO_ATOS,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

## Lote (2026-11-24)

O sistema tinha **3** atos pendentes.
""",
}


CENSO_ATOS_DATA_NA_FRASE = {
    **CENSO_ATOS,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

O sistema tinha **3** atos em 2026-11-24; hoje a fila é outra.
""",
}
