"""Fixtures do domínio `alvos` do gate.

Cada dicionário é `caminho relativo -> conteúdo`: `arvore._repo` monta a árvore
em diretório temporário e nenhuma fixture depende do repositório real. Espelha
`wyd_ops/gate/checks/alvos.py`.
"""

ALVOS_CARGO = """[package]
name = "wyd-db"

[[test]]
name = "sistema_pg"
path = "tests/sistema/sistema_pg.rs"

[[test]]
name = "contrato_api_migrate"
path = "tests/contrato/contrato_api_migrate.rs"
"""


ALVOS_GUIA = """# Guia de teste

## 1. Os alvos

| Alvo | Prova | Banco | Estado |
|---|---|---|---|
| `sistema_pg` | schema por `psql` | sim | 13/13 em 2026-11-25 |
| `contrato_api_migrate` | API de `migrate` | não | 1 passed em 2026-11-26 |
| `contrato_catalogo` | catálogo × série | não | planejado |
| `sistema_sessoes` | papel e view | sim | planejado |
"""


ALVOS_OK = {
    "crates/wyd-db/Cargo.toml": ALVOS_CARGO,
    "wyd-docs/docs/sistemas/wyd-db/guia-teste/index.md": ALVOS_GUIA,
    "planejamento-0.1.0/wyd-db/specs/index.md": """# Índice da suíte

| Alvo (`Cargo.toml`) | Arquivo |
|---|---|
| `sistema_pg` | `sistema/sistema_pg.rs` |
| `contrato_migrations` | `contrato/contrato_migrations.rs` |

`cargo test -p wyd-db --test sistema_pg`
""",
}


ALVOS_SEM_BLOCO_TEST = {
    "crates/wyd-db/Cargo.toml": """[package]
name = "wyd-db"

# Um alvo por nível: o Cargo descobre `tests/<nível>.rs` sozinho.
""",
    "crates/wyd-db/tests/sistema.rs": "//! Alvo do nível sistema.\n",
    "crates/wyd-db/tests/contrato.rs": "//! Alvo do nível contrato.\n",
    "wyd-docs/docs/sistemas/wyd-db/guia-teste/index.md": ALVOS_GUIA,
    "planejamento-0.1.0/wyd-db/specs/index.md": """# Índice da suíte

| Alvo (`Cargo.toml`) | Arquivo |
|---|---|
| `sistema` | `tests/sistema.rs` |
| `contrato` | `tests/contrato.rs` |

`cargo test -p wyd-db --test sistema`
""",
}


ALVOS_COMANDO_INEXISTENTE = {
    **ALVOS_OK,
    "planejamento-0.1.0/wyd-db/specs/index.md": """# Índice da suíte

| Alvo (`Cargo.toml`) | Arquivo |
|---|---|
| `sistema_pg` | `sistema/sistema_pg.rs` |

`cargo test -p wyd-db --test contrato_forma --test alvo_fantasma`
""",
}


ALVOS_TABELA_INEXISTENTE = {
    **ALVOS_OK,
    "planejamento-0.1.0/wyd-db/specs/index.md": """# Índice da suíte

| Alvo (`Cargo.toml`) | Arquivo |
|---|---|
| `sistema_pg` | `sistema/sistema_pg.rs` |
| `contrato_forma` | `contrato/contrato_forma.rs` |
""",
}


ALVOS_PROSA_OK = {
    **ALVOS_OK,
    "wyd-docs/docs/sistemas/wyd-db/guia-teste/pagina.md": """# Página

O alvo `sistema_pg` abre conexão; os alvos `sistema_pg` e `contrato_migrations` são citados
na mesma frase. Ficam fora o alvo `P`, o alvo `crates/wyd-db/tests/sistema/sistema_pg.rs` e o
alvo `integração`, que não são nomes de alvo.
""",
}


ALVOS_PROSA_INEXISTENTE = {
    **ALVOS_OK,
    "wyd-docs/docs/sistemas/wyd-db/guia-teste/pagina.md": """# Página

Aplicar no alvo `contrato_forma` antes do corte.
""",
}


ALVOS_TEST_SEM_COMANDO = {
    **ALVOS_OK,
    "wyd-docs/docs/sistemas/wyd-db/guia-teste/pagina.md": """# Página

O nome do alvo não mudou na reorganização (`--test sistema_pg`, `--test contrato_forma`,
`--test alvo_fantasma`).
""",
}


ALVOS_COMANDO_PLANEJADO = {
    **ALVOS_OK,
    "planejamento-0.1.0/wyd-db/docs/roadmap/WYDDB-028.md": """# WYDDB-028

## DoD

- [ ] O alvo é declarado e roda com `cargo test -p wyd-db --test contrato_catalogo`.
""",
}


ALVOS_COMANDO_PLANEJADO_SEM_MARCA = {
    **ALVOS_OK,
    "planejamento-0.1.0/wyd-db/docs/roadmap/WYDDB-028.md": """# WYDDB-028

Rode `cargo test -p wyd-db --test contrato_catalogo` antes do corte.
""",
}


ALVOS_PLANEJADO_JA_EXECUTADO = {
    **ALVOS_OK,
    "wyd-docs/docs/sistemas/wyd-db/guia-teste/index.md": ALVOS_GUIA.replace(
        "| `contrato_catalogo` | catálogo × série | não | planejado |",
        "| `contrato_catalogo` | catálogo × série | não | 12/12 em 2026-11-27 |",
    ),
    "planejamento-0.1.0/wyd-db/docs/roadmap/WYDDB-028.md": """# WYDDB-028

## DoD

- [ ] O alvo é declarado e roda com `cargo test -p wyd-db --test contrato_catalogo`.
""",
}


ALVOS_MANIFESTO_QUEBRADO = {
    **ALVOS_OK,
    "planejamento-0.1.0/wyd-db/skills/test/provar/SKILL.md": """# Provar

```bash
cargo test --manifest-path crates/wyd-db/Cargo.toml \\
    --test contrato_forma -- --test-threads=1
```
""",
}


ALVOS_OUTRO_CRATE = {
    **ALVOS_OK,
    "planejamento-0.1.0/wyd-db/skills/test/provar/SKILL.md": """# Provar

```bash
cargo test -p wyd-protocol --test sistema_pg
```
""",
}


ALVOS_SEM_PLANEJADOS = {
    **ALVOS_OK,
    "wyd-docs/docs/sistemas/wyd-db/guia-teste/index.md": ALVOS_GUIA.replace(
        "| não | planejado |", "| não | 12/12 em 2026-11-27 |"
    ).replace("| sim | planejado |", "| sim | 4/4 em 2026-11-27 |"),
}


ALVOS_GUIA_SEM_TABELA = {
    **ALVOS_OK,
    "wyd-docs/docs/sistemas/wyd-db/guia-teste/index.md": """# Guia de teste

## 1. Os alvos

Sem tabela: a lista de alvos saiu da página.
""",
}
