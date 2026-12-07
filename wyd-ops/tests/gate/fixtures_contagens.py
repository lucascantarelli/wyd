"""Fixtures do domínio `contagens` do gate.

Cada dicionário é `caminho relativo -> conteúdo`: `arvore._repo` monta a árvore
em diretório temporário e nenhuma fixture depende do repositório real. Espelha
`wyd_ops/gate/checks/contagens.py`.
"""

REQUISITOS_TABELA_OK = {
    "wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md": """# Estrutura

| Sistema | Módulo/área | Documento dono | Evidência de organização |
|---|---|---|---|
| `wyd-db` | banco | `docs/specs/requisitos.md` | 1 RF + 1 RNF |
""",
    "planejamento-0.1.0/wyd-db/docs/specs/requisitos-funcionais.md": "`RF-DB-001` login.\n",
    "planejamento-0.1.0/wyd-db/docs/specs/requisitos-nao-funcionais.md": "`RNF-DB-001` cobertura.\n",
}


REQUISITOS_TABELA_DIVERGENTE = {
    **REQUISITOS_TABELA_OK,
    "wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md": """# Estrutura

| Sistema | Módulo/área | Documento dono | Evidência de organização |
|---|---|---|---|
| `wyd-db` | banco | `docs/specs/requisitos.md` | 2 RF + 1 RNF |
""",
}


CONTAGEM_OK = {
    "planejamento-0.1.0/wyd-db/migrations-checklist.md": """# Checklist

## 2. Arquivos

| Nº | Página | Tab. |
|---|---|---|
| 0001 | `0001_bootstrap.md` | 2 |
""",
    "planejamento-0.1.0/wyd-db/ddl-confirmado.md": """# DDL

CREATE TABLE exemplo (id integer);
""",
    "planejamento-0.1.0/wyd-db/plano-migrations.md": """# Plano

0001_bootstrap.sql
""",
    "wyd-docs/docs/sistemas/wyd-db/guia.md": """# Guia

**Estado:** aceito
""",
    "wyd-docs/docs/index.md": """# Portal
""",
}
