"""Fixtures do domínio `antiskip` do gate.

Cada dicionário é `caminho relativo -> conteúdo`: `arvore._repo` monta a árvore em diretório
temporário e nenhuma fixture depende do repositório real. Espelha `wyd_ops/gate/checks/antiskip.py`.
"""

ANTISKIP_MATRIZ = """# Matriz de capacidades

## 2. Alvos

| `CAP-nn` | Propriedade | Cenário | Requisito | Lugar |
|---|---|---|---|---|
| `CAP-01` | a série é contígua | `serie_contigua` | `RNF-DB-008` | `alvos/contrato-migrations.md` · `contrato_migrations` |
| `CAP-02` | a sessão viva é única | `sessao_unica` | `RN-DB-001` | `alvos/sistema-sessoes.md` · `sistema_sessoes` |
"""

ANTISKIP_INDICE = """# Índice da suíte

## 2. Alvo → arquivo

| Alvo (`Cargo.toml`) | Arquivo | Tipo |
|---|---|---|
| `contrato_migrations` | `contrato/contrato_migrations.rs` | contrato |
| `sistema_sessoes` | `sistema/sistema_sessoes.rs` | sistema |
"""

ANTISKIP_CARGO = """[package]
name = "wyd-db"

[[test]]
name = "contrato_migrations"
path = "tests/contrato/contrato_migrations.rs"

[[test]]
name = "sistema_sessoes"
path = "tests/sistema/sistema_sessoes.rs"
"""

ANTISKIP_FONTE = """#[test]
fn sessao_viva() {
    let dsn = std::env::var("WYD_DB_TEST_URL").unwrap_or_else(|_| panic!("WYD_DB_TEST_URL"));
    assert!(!dsn.is_empty());
}
"""

ANTISKIP_FONTE_IGNORE = """#[test]
#[ignore = "roda só à mão"]
fn sessao_viva() {
    assert!(true);
}
"""

ANTISKIP_FONTE_SKIP = """#[test]
fn sessao_viva() {
    let caso = "SKIP";
    assert_eq!(caso, "SKIP");
}
"""

ANTISKIP_FONTE_SILENCIO = """#[test]
fn sessao_viva() {
    if std::env::var("WYD_DB_TEST_URL").is_err() {
        return;
    }
    assert!(true);
}
"""

ANTISKIP_FONTE_DATABASE_URL = """#[test]
fn sessao_viva() {
    let dsn = std::env::var("DATABASE_URL").expect("dsn");
    assert!(!dsn.is_empty());
}
"""

_ANTISKIP_BASE = {
    "planejamento-0.1.0/wyd-db/specs/regras/capacidades.md": ANTISKIP_MATRIZ,
    "planejamento-0.1.0/wyd-db/specs/index.md": ANTISKIP_INDICE,
    "crates/wyd-db/Cargo.toml": ANTISKIP_CARGO,
    "crates/wyd-db/tests/contrato/contrato_migrations.rs": ANTISKIP_FONTE,
    "crates/wyd-db/tests/sistema/sistema_sessoes.rs": ANTISKIP_FONTE,
}

ANTISKIP_OK = dict(_ANTISKIP_BASE)

ANTISKIP_IGNORE = {
    **_ANTISKIP_BASE,
    "crates/wyd-db/tests/contrato/contrato_migrations.rs": ANTISKIP_FONTE_IGNORE,
}

ANTISKIP_SKIP = {**_ANTISKIP_BASE, "crates/wyd-db/tests/sistema/sistema_sessoes.rs": ANTISKIP_FONTE_SKIP}

# `#[ignore]` em crate fora do aceite: a regra vale para o workspace inteiro.
ANTISKIP_IGNORE_FORA = {
    **_ANTISKIP_BASE,
    "crates/wyd-launcher/tests/paridade_local.rs": ANTISKIP_FONTE_IGNORE,
}

ANTISKIP_SILENCIO = {
    **_ANTISKIP_BASE,
    "crates/wyd-db/tests/sistema/sistema_sessoes.rs": ANTISKIP_FONTE_SILENCIO,
}

ANTISKIP_DATABASE_URL = {
    **_ANTISKIP_BASE,
    "crates/wyd-db/tests/sistema/sistema_sessoes.rs": ANTISKIP_FONTE_DATABASE_URL,
}

# Linha sem alvo: a capacidade não diz quem a prova.
ANTISKIP_CAP_SEM_ALVO = {
    **_ANTISKIP_BASE,
    "planejamento-0.1.0/wyd-db/specs/regras/capacidades.md": """| `CAP-01` | a série é contígua | `serie_contigua` | `RNF-DB-008` | `alvos/contrato-migrations.md` |
| `CAP-02` | a sessão viva é única | `sessao_unica` | `RN-DB-001` | `alvos/sistema-sessoes.md` · `sistema_sessoes` |
""",
}

# Alvo da tabela sem nenhuma linha de `CAP`: é o defeito que a matriz tem de pegar.
ANTISKIP_ALVO_SEM_CAP = {
    **_ANTISKIP_BASE,
    "planejamento-0.1.0/wyd-db/specs/index.md": """| Alvo (`Cargo.toml`) | Arquivo | Tipo |
|---|---|---|
| `contrato_migrations` | `contrato/contrato_migrations.rs` | contrato |
| `sistema_sessoes` | `sistema/sistema_sessoes.rs` | sistema |
| `reversibilidade_pg` | `sistema/reversibilidade_pg.rs` | sistema |
""",
}

# A mesma tabela, com a frase de isenção escrita na página dona.
ANTISKIP_ALVO_ISENTO = {
    **_ANTISKIP_BASE,
    "planejamento-0.1.0/wyd-db/specs/index.md": """| Alvo (`Cargo.toml`) | Arquivo | Tipo |
|---|---|---|
| `contrato_migrations` | `contrato/contrato_migrations.rs` | contrato |
| `sistema_sessoes` | `sistema/sistema_sessoes.rs` | sistema |
| `reversibilidade_pg` | `sistema/reversibilidade_pg.rs` | sistema |
""",
    "planejamento-0.1.0/wyd-db/specs/regras/capacidades.md": ANTISKIP_MATRIZ
    + """
## 7. Censo

| Medida | Número | Fonte |
|---|---:|---|
| alvos | **3** | `../index.md` §2 — a matriz cita 2 porque `reversibilidade_pg` não tem linha de `CAP` própria |
""",
}

ANTISKIP_SEM_MATRIZ = {
    "crates/wyd-db/Cargo.toml": ANTISKIP_CARGO,
    "planejamento-0.1.0/wyd-db/specs/index.md": ANTISKIP_INDICE,
    "crates/wyd-db/tests/sistema/sistema_sessoes.rs": ANTISKIP_FONTE,
}
