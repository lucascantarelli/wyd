"""Fixtures do domínio `hoje` do gate.

Cada dicionário é `caminho relativo -> conteúdo`: `arvore._repo` monta a árvore
em diretório temporário e nenhuma fixture depende do repositório real. Espelha
`wyd_ops/gate/checks/hoje.py`.
"""

from __future__ import annotations

from .fixtures_capacidades import (
    CAPACIDADES_DONO,
)
from .fixtures_censos import (
    CENSO_ATOS,
)
from .fixtures_lacunas import (
    LACUNA_WYD_DB,
)

HOJE_BASE = {
    **CENSO_ATOS,
    **LACUNA_WYD_DB,
    "planejamento-0.1.0/wyd-db/specs/regras/capacidades.md": CAPACIDADES_DONO,
    # Medidas da `contagens`: a série (2 arquivos, 9 `Tab.`), o censo de fontes e as páginas do site.
    "planejamento-0.1.0/wyd-db/migrations-checklist.md": """# Checklist

## 2. Arquivos

| # | Página | Tab. |
|---|---|---|
| 0033 | `0033_x.md` | 4 |
| 0034 | `0034_y.md` | 5 |
""",
    "wyd-docs/docs/index.md": "# Site\n",
}


HOJE_ATOS_VELHO = {
    **HOJE_BASE,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

Hoje o sistema tem **3** atos pendentes.
""",
}


HOJE_ATOS_OK = {
    **HOJE_BASE,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

Hoje o sistema tem **2** atos pendentes.
""",
}


HOJE_SECAO_DATADA = {
    **HOJE_BASE,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

## Lote (2026-11-24)

Hoje o sistema tinha **3** atos pendentes.
""",
}


HOJE_CAPACIDADES_VELHO = {
    **HOJE_BASE,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

Hoje a matriz está **14 de 39** capacidades cobertas.
""",
}


HOJE_SEM_UNIDADE = {
    **HOJE_BASE,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

Hoje o sistema tem **3** pendências.
""",
}


HOJE_CONTEXTO_DONO = {
    **HOJE_BASE,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

A leva `docs/` tinha **141** atos; hoje **3** no sistema, `pendencias-de-fechamento.md` §6.6.22.1.
""",
}


HOJE_CONTEXTO_UNIDADE = {
    **HOJE_BASE,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

Hoje o total de atos é **3**.
""",
}


HOJE_CONTEXTO_OK = {
    **HOJE_BASE,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

Hoje o total de atos é **2**.
""",
}


HOJE_CONTEXTO_AMBIGUO = {
    **HOJE_BASE,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

Hoje **31** das 40 linhas têm página, `docs/specs/rastreabilidade.md` §2.
""",
}


HOJE_CONTAGENS_VELHO = {
    **HOJE_BASE,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

Hoje a checklist da série mede 3 arquivos e 9 `Tab.`, não 2.
""",
}


HOJE_CONTAGENS_FONTES = {
    **HOJE_BASE,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

O censo tem hoje **999** fontes publicadas.
""",
}


HOJE_CONTAGENS_SITE = {
    **HOJE_BASE,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

O site publica hoje **999** páginas do site.
""",
}


HOJE_CONTAGENS_MATERIALIZADA = {
    **HOJE_BASE,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

A série materializada tem hoje **28** arquivos, seis sem página escrita.
""",
}


HOJE_CONTAGENS_AMBIGUO = {
    **HOJE_BASE,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

Recortes não fecham: hoje 45 arquivos, 109 citações e 49 menções.
""",
}


HOJE_CONTAGENS_OUTRO_CONJUNTO = {
    **HOJE_BASE,
    "wyd-docs/docs/sistemas/wyd-ops/pagina.md": """# Página

Hoje **111** tabelas em `content`/`game`/`portal`/`ops`.
""",
}
