"""Fixtures do domínio `lacunas` do gate.

Cada dicionário é `caminho relativo -> conteúdo`: `arvore._repo` monta a árvore
em diretório temporário e nenhuma fixture depende do repositório real. Espelha
`wyd_ops/gate/checks/lacunas.py`.
"""

LACUNA_OK = {
    "planejamento-1.0.0/wyd-teste/lacunas.md": """# Lacunas de teste

## 2. Lacunas

| ID | Pergunta | Evidência |
|---|---|---|
| `LT-01` | o item foi decidido? | **fechada** (2026-01-01: decidido); evidência em `planejamento-1.0.0/wyd-teste/evidencia.md` |
""",
    "planejamento-1.0.0/wyd-teste/evidencia.md": """# Evidência

`LT-01` decidido: o artefato existe e trata do item.
""",
}


LACUNA_SEM_EVIDENCIA = {
    "planejamento-1.0.0/wyd-teste/lacunas.md": LACUNA_OK["planejamento-1.0.0/wyd-teste/lacunas.md"],
}


LACUNA_WYD_DB = {
    "planejamento-1.0.0/wyd-db/lacunas.md": """# Lacunas de teste

Medido em 2026-11-27.

## 1. Situação em uma linha

| Grupo | Quantas | Bloqueadas | Fechadas |
|---|---:|---:|---:|
| Lacunas (`B`/`A`/`M`) | 39 | 3 (`A11`) | 36 (`B1`) |

## 2. Lacunas

| ID | Pergunta | Evidência |
|---|---|---|
| `B1` | o item foi decidido? | **fechada** (2026-01-01: decidido); evidência em `planejamento-1.0.0/wyd-db/evidencia.md` |
""",
    "planejamento-1.0.0/wyd-db/evidencia.md": """# Evidência

`B1` decidido: o artefato existe e trata do item.
""",
}


LACUNA_CITACAO_OK = {
    **LACUNA_WYD_DB,
    "wyd-docs/docs/sistemas/wyd-db/pagina.md": """# Página

O `wyd-db` tem 39 lacunas: 0 abertas, 36 fechadas e 3 externas.
""",
}


LACUNA_CITACAO_VELHA = {
    **LACUNA_WYD_DB,
    "wyd-docs/docs/sistemas/wyd-db/pagina.md": """# Página

O `wyd-db` tem 39 lacunas: 0 abertas, 35 fechadas e 3 externas.
""",
}


LACUNA_CITACAO_HISTORICA = {
    **LACUNA_WYD_DB,
    "wyd-docs/docs/sistemas/wyd-db/pagina.md": """# Página

## 2. Lote (2026-11-24)

As 38 lacunas seguem 0/0/35/3.
""",
}


LACUNA_CITACAO_MOTIVOS = {
    **LACUNA_WYD_DB,
    "wyd-docs/docs/sistemas/wyd-db/pagina.md": """# Página

Em 2026-11-24 o `wyd-db` tinha 38 lacunas.

As 35 lacunas fechadas subiram de 35 para 36 no lote seguinte.
""",
}


OPS_LEDGER_PROPRIO = {
    **LACUNA_OK,
    "planejamento-1.0.0/wyd-ops/docs/lacunas.md": """# Lacunas do wyd-ops

## 2. Lacunas

| ID | Pergunta | Estado |
|---|---|---|
| `OPS-01` | a primeira foi decidida? | **fechada** (2026-01-01: decidida) |
| `OPS-02` | a segunda foi decidida? | **fechada** (2026-01-02: decidida) |
| `OPS-03` | a terceira ainda bloqueia? | **bloqueada** (aguarda execução) |
""",
}


OPS_LEDGER_PROPRIO_OK = {
    **OPS_LEDGER_PROPRIO,
    "planejamento-1.0.0/wyd-ops/wyd-ops-1.0.0.md": """# wyd-ops

Duas lacunas fecharam neste ciclo.
""",
    "planejamento-1.0.0/status-planejamento.md": """# Status

## 3. Lacunas abertas

| Sistema | Páginas | Planejamento | Ledger | Abertas |
|---|---:|---|---|---:|
| `wyd-ops` | 56 | 7 `RF-OPS` | `OPS-03` bloqueada | 1 |
""",
}


OPS_LEDGER_STATUS_NAO_FECHADA = {
    **OPS_LEDGER_PROPRIO,
    "planejamento-1.0.0/status-planejamento.md": """# Status

**Não estão fechadas:** `OPS-01`

""",
}


OPS_LEDGER_STATUS_APROVADA = {
    **OPS_LEDGER_PROPRIO,
    "planejamento-1.0.0/status-planejamento.md": """# Status

| Decisão | Item | Estado |
|---|---|---|
| `OPS-03` | execução pendente | aprovada |
""",
}


OPS_LEDGER_DASHBOARD_DIVERGENTE = {
    **OPS_LEDGER_PROPRIO,
    "planejamento-1.0.0/wyd-ops/wyd-ops-1.0.0.md": """# wyd-ops

Três lacunas fecharam neste ciclo.
""",
}
