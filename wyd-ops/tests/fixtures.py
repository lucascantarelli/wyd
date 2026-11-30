"""Fixtures mínimas, centralizadas, para cada regra do gate.

Cada dicionário é `caminho relativo -> conteúdo`. Os testes criam a árvore em um
diretório temporário; nenhuma fixture depende do repositório real.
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
    "planejamento-1.0.0/wyd-teste/lacunas.md": LACUNA_OK[
        "planejamento-1.0.0/wyd-teste/lacunas.md"
    ],
}

SKILLS_OK = {
    "planejamento-1.0.0/wyd-ops/docs/planos/verificacao-de-skills-e-integracoes.md": """# Verificação — fixture

### 2.1 Cobertura

| Skill | Carregador nomeado |
|---|---|

## 3. Matriz
""",
    ".agents/skills/README.md": """# Skills — roteador

| Tarefa | Skill |
|---|---|
| planejar | [`planejar-sistema`](comuns/planejar-sistema/SKILL.md) |
| auditar | [`auditar-planejamento`](comuns/auditar-planejamento/SKILL.md) |
""",
    ".agents/skills/comuns/planejar-sistema/SKILL.md": """---
name: planejar-sistema
description: fixture do gate
---

# Planejar sistema

Fixture.
""",
    ".agents/skills/comuns/auditar-planejamento/SKILL.md": """---
name: auditar-planejamento
description: fixture do gate
---

# Auditar planejamento

Fixture.
""",
    "planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md": """# Template

## 3. Skills — lista fechada

| Skill | Onde existe |
|---|---|
| `planejar-sistema` | `.agents/skills/` |
| `auditar-planejamento` | `.agents/skills/` |

## 4. Regras

Uma issue, uma página.
""",
    ".github/ISSUE_TEMPLATE/tarefa.yml": """name: Tarefa
description: fixture do gate
title: "[tarefa] "
labels: ["enhancement"]
body:
  - type: dropdown
    id: skill_principal
    attributes:
      options:
        - auditar-planejamento
        - planejar-sistema
    validations:
      required: true
  - type: dropdown
    id: mcp
    attributes:
      options:
        - nenhum
  - type: checkboxes
    id: integracoes
    attributes:
      options:
        - label: Nenhuma
  - type: textarea
    id: evidencia
    attributes:
      label: Evidência de verificação
""",
    "planejamento-1.0.0/wyd-teste/docs/roadmap/roadmap.md": """# Roadmap

| Página |
|---|
| [`WYDX-F1`](WYDX-F1.md) §Skills |
""",
    "planejamento-1.0.0/wyd-teste/docs/roadmap/WYDX-F1.md": """# WYDX-F1 — fatia de teste

> Pergunta: "a fatia de teste entrega o contrato mínimo?"
> Público: Desenvolvimento e agentes
> Dono: `wyd-teste`
> Base: fixture do gate
> Revisado em: 2026-01-01

**Estado:** proposto
**Fase:** F1
**Gate de verificação:** `python -m gate fast --root ..`

## Contexto

Fixture mínima para a regra de skills.

## Entregável

Uma página de issue no padrão único.

## DoD

- [ ] o gate `skills` passa.

## Fora de escopo

Implementação de produção.

## Depende de

Nada.

## Skills

| campo | valor |
|---|---|
| `skill_principal` | `planejar-sistema` |

**Dono do valor:** equipe de teste

## Evidência ao fechar

Saída verde do gate `skills`.
""",
}

SKILLS_REPETE_FASE = {
    **SKILLS_OK,
    "planejamento-1.0.0/wyd-teste/docs/roadmap/roadmap.md": """# Roadmap

| Página |
|---|
| [`WYDX-F1`](WYDX-F1.md) §Skills |

| Fase | F1 |
""",
}

# O formulário oferece uma skill fora da §3 e omite a outra: as duas direções reprovam.
SKILLS_FORMULARIO_DIVERGENTE = {
    **SKILLS_OK,
    ".github/ISSUE_TEMPLATE/tarefa.yml": """name: Tarefa
description: fixture divergente
title: "[tarefa] "
labels: ["enhancement"]
body:
  - type: dropdown
    id: skill_principal
    attributes:
      options:
        - planejar-sistema
        - skill-inventada
    validations:
      required: true
  - type: dropdown
    id: mcp
    attributes:
      options:
        - nenhum
  - type: checkboxes
    id: integracoes
    attributes:
      options:
        - label: Nenhuma
  - type: textarea
    id: evidencia
    attributes:
      label: Evidência de verificação
""",
}

REQUISITOS_TABELA_OK = {
    "wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md": """# Estrutura

| Sistema | Módulo/área | Documento dono | Evidência de organização |
|---|---|---|---|
| `wyd-db` | banco | `docs/specs/requisitos.md` | 1 RF + 1 RNF |
""",
    "planejamento-1.0.0/wyd-db/docs/specs/requisitos-funcionais.md": "`RF-DB-001` login.\n",
    "planejamento-1.0.0/wyd-db/docs/specs/requisitos-nao-funcionais.md": "`RNF-DB-001` cobertura.\n",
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
    "planejamento-1.0.0/wyd-db/migrations-checklist.md": """# Checklist

## 2. Arquivos

| Nº | Página | Tab. |
|---|---|---|
| 0001 | `0001_bootstrap.md` | 2 |
""",
    "planejamento-1.0.0/wyd-db/ddl-confirmado.md": """# DDL

CREATE TABLE exemplo (id integer);
""",
    "planejamento-1.0.0/wyd-db/plano-migrations.md": """# Plano

0001_bootstrap.sql
""",
    "wyd-docs/docs/sistemas/wyd-db/guia.md": """# Guia

**Estado:** aceito
""",
    "wyd-docs/docs/index.md": """# Portal
""",
}

CENSO_OK = {
    "wyd-docs/docs/sistemas/wyd-db/a.md": """# A

**Estado:** proposto
""",
    "planejamento-1.0.0/wyd-db/src/b.md": """# B

**Estado:** aceito
""",
    "planejamento-1.0.0/wyd-db/migrations/0001_bootstrap.md": """# Migration

**Estado:** proposto
""",
    "planejamento-1.0.0/wyd-db/tests/t.md": """# Teste

**Estado:** aceito
""",
    "planejamento-1.0.0/wyd-db/docs/specs/rastreabilidade.md": """# Rastreabilidade

## 2. Requisitos

| Requisito | História | Ator | Estado | Teste | Issue | Entrega | Nota |
|---|---|---|---|---|---|---|---|
| `RF-DB-001` | login | ator | ok | `P` | — | onda 1 | nota |
""",
    "planejamento-1.0.0/wyd-db/pendencias-de-fechamento.md": """# Pendências

| ID | Situação |
|---|---|
| `Q-BLK-01` | aberta |
""",
}

CENSO_ATOS = {
    **CENSO_OK,
    "planejamento-1.0.0/wyd-db/pendencias-de-fechamento.md": """# Pendências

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

SITE_OK = {
    "index.html": """<html><body><aside class="barra"></aside><h1>Home</h1>
<a href="alvo.html">alvo</a></body></html>""",
    "alvo.html": """<html><body><aside class="barra"></aside><h1>Alvo</h1></body></html>""",
}

SITE_QUEBRADO = {
    **SITE_OK,
    "index.html": """<html><body><aside class="barra"></aside><h1>Home</h1>
<a href="falta.html">quebrado</a></body></html>""",
}

# Link para diretório resolve `index.html`, como o site publicado.
SITE_DIRETORIO = {
    "index.html": """<html><body><aside class="barra"></aside><h1>Home</h1>
<a href="pasta/">pasta</a></body></html>""",
    "pasta/index.html": """<html><body><aside class="barra"></aside><h1>Pasta</h1></body></html>""",
}

# Link relativo com `..` é normalizado antes de existir.
SITE_RELATIVO = {
    "index.html": """<html><body><aside class="barra"></aside><h1>Home</h1>
<a href="sub/pagina.html">sub</a></body></html>""",
    "alvo.html": """<html><body><aside class="barra"></aside><h1>Alvo</h1></body></html>""",
    "sub/pagina.html": """<html><body><aside class="barra"></aside><h1>Sub</h1>
<a href="../alvo.html">alvo</a></body></html>""",
}

# Sintaxe 1.x citada em code span não é uso; fora dele reprova.
SINTAXE_1X_CITADA = {
    "wyd-docs/docs/sistemas/wyd-teste/pagina.md": """# Página

O bloco `!!! nota` é citado como exemplo.
""",
}

SINTAXE_1X_USADA = {
    "wyd-docs/docs/sistemas/wyd-teste/pagina.md": """# Página

!!! nota

Conteúdo.
""",
}


def site_repetido(paginas: int) -> dict[str, str]:
    """Site válido com N páginas e link cruzado; volume força o parse em processos."""
    return {
        f"p{indice:02d}.html": (
            '<html><body><aside class="barra"></aside>'
            f"<h1>Página {indice}</h1>"
            f'<a href="p{(indice + 1) % paginas:02d}.html">próxima</a>'
            "</body></html>"
        )
        for indice in range(paginas)
    }


def site_com_falhas(paginas: int) -> dict[str, str]:
    """Site com N páginas, cada uma com link quebrado e duas âncoras inexistentes.

    O volume (`>= 32`) força o caminho paralelo quando há `fork`; o link remoto aponta
    para uma página que também está no lote, então o alvo já foi analisado e a ordem dos
    problemas não depende de análise sob demanda.
    """
    return {
        f"p{indice:02d}.html": (
            '<html><body><aside class="barra"></aside>'
            f"<h1>Página {indice}</h1>"
            f'<a href="falta-{indice:02d}.html">quebrado</a>'
            '<a href="#nao-existe">âncora local</a>'
            f'<a href="p{(indice + 1) % paginas:02d}.html#sumiu">âncora remota</a>'
            "</body></html>"
        )
        for indice in range(paginas)
    }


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
    "planejamento-1.0.0/wyd-db/tests/index.md": """# Índice da suíte

| Alvo (`Cargo.toml`) | Arquivo |
|---|---|
| `sistema_pg` | `sistema/sistema_pg.rs` |
| `contrato_migrations` | `contrato/contrato_migrations.rs` |

`cargo test -p wyd-db --test sistema_pg`
""",
}

ALVOS_COMANDO_INEXISTENTE = {
    **ALVOS_OK,
    "planejamento-1.0.0/wyd-db/tests/index.md": """# Índice da suíte

| Alvo (`Cargo.toml`) | Arquivo |
|---|---|
| `sistema_pg` | `sistema/sistema_pg.rs` |

`cargo test -p wyd-db --test contrato_forma --test alvo_fantasma`
""",
}

ALVOS_TABELA_INEXISTENTE = {
    **ALVOS_OK,
    "planejamento-1.0.0/wyd-db/tests/index.md": """# Índice da suíte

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
    "planejamento-1.0.0/wyd-db/docs/roadmap/WYDDB-028.md": """# WYDDB-028

## DoD

- [ ] O alvo é declarado e roda com `cargo test -p wyd-db --test contrato_catalogo`.
""",
}

ALVOS_COMANDO_PLANEJADO_SEM_MARCA = {
    **ALVOS_OK,
    "planejamento-1.0.0/wyd-db/docs/roadmap/WYDDB-028.md": """# WYDDB-028

Rode `cargo test -p wyd-db --test contrato_catalogo` antes do corte.
""",
}

ALVOS_PLANEJADO_JA_EXECUTADO = {
    **ALVOS_OK,
    "wyd-docs/docs/sistemas/wyd-db/guia-teste/index.md": ALVOS_GUIA.replace(
        "| `contrato_catalogo` | catálogo × série | não | planejado |",
        "| `contrato_catalogo` | catálogo × série | não | 12/12 em 2026-11-27 |",
    ),
    "planejamento-1.0.0/wyd-db/docs/roadmap/WYDDB-028.md": """# WYDDB-028

## DoD

- [ ] O alvo é declarado e roda com `cargo test -p wyd-db --test contrato_catalogo`.
""",
}

ALVOS_MANIFESTO_QUEBRADO = {
    **ALVOS_OK,
    "planejamento-1.0.0/wyd-db/skills/test/provar/SKILL.md": """# Provar

```bash
cargo test --manifest-path crates/wyd-db/Cargo.toml \\
    --test contrato_forma -- --test-threads=1
```
""",
}

ALVOS_OUTRO_CRATE = {
    **ALVOS_OK,
    "planejamento-1.0.0/wyd-db/skills/test/provar/SKILL.md": """# Provar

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
    "planejamento-1.0.0/wyd-db/tests/specs/capacidades.md": CAPACIDADES_DONO,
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
    "planejamento-1.0.0/wyd-db/tests/specs/capacidades.md": CAPACIDADES_DONO.replace(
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


HOJE_BASE = {
    **CENSO_ATOS,
    **LACUNA_WYD_DB,
    "planejamento-1.0.0/wyd-db/tests/specs/capacidades.md": CAPACIDADES_DONO,
    # Medidas da `contagens`: a série (2 arquivos, 9 `Tab.`), o censo de fontes e as páginas do site.
    "planejamento-1.0.0/wyd-db/migrations-checklist.md": """# Checklist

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


WORKFLOWS_CI = """name: CI

on: [push]

jobs:
  gate-code:
    name: gate-code
    runs-on: ubuntu-latest
    steps: []
  verificar:
    name: gate-docs
    runs-on: ubuntu-latest
    steps: []
  notificar:
    name: notificar resultado
    runs-on: ubuntu-latest
    steps: []
"""

WORKFLOWS_PAGINAS = """name: Pages

on: [push]

jobs:
  publicar:
    name: publicar no GitHub Pages
    runs-on: ubuntu-latest
    steps: []
"""

WORKFLOWS_OK = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    ".github/workflows/pages.yml": WORKFLOWS_PAGINAS,
    "planejamento-1.0.0/wyd-teste/pagina.md": """# Página

O workflow `.github/workflows/ci.yml` roda o job `gate-code` e o check `gate-docs`.

O workflow `pages.yml` publica o site.
""",
}

WORKFLOWS_ARQUIVO_INEXISTENTE = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    "planejamento-1.0.0/wyd-teste/pagina.md": """# Página

O workflow `.github/workflows/security.yml` roda o audit.
""",
}

WORKFLOWS_NOME_INEXISTENTE = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    "planejamento-1.0.0/wyd-teste/pagina.md": """# Página

O workflow `code.yml` concentrava fmt, clippy e teste.
""",
}

WORKFLOWS_NOME_SEM_CONTEXTO = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    "planejamento-1.0.0/wyd-teste/pagina.md": """# Página

A cobertura sai do `ci.yml` e o `fmt` também roda no `ci.yml`.
""",
}

WORKFLOWS_REMOVIDO_SEM_CONTEXTO = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    "planejamento-1.0.0/wyd-teste/pagina.md": """# Página

O antigo `code.yml` usava `rustup component add`.
""",
}

WORKFLOWS_HISTORICO = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    "planejamento-1.0.0/wyd-teste/pagina.md": """# Página

## 2. Decisão (2026-11-26)

O workflow `security.yml` foi removido na centralização.
""",
}

WORKFLOWS_SECAO_DATADA = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    "planejamento-1.0.0/wyd-teste/pagina.md": """# Página

## 2. Decisão (2026-11-26)

O workflow `security.yml` roda o audit.
""",
}

WORKFLOWS_JOB_INEXISTENTE = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    "planejamento-1.0.0/wyd-teste/pagina.md": """# Página

O job `gate-imagens` publica a imagem do site.
""",
}

WORKFLOWS_FORA_DE_ESCOPO = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    ".github/dependabot.yml": "version: 2\n",
    "docker-compose.yml": "services: {}\n",
    "planejamento-1.0.0/wyd-teste/pagina.md": """# Página

O site não tem `mkdocs.yml` nem `.pre-commit-config.yaml`.

O `code.yml` aparece aqui só como nome de arquivo.

O `mkdocs.yml` é caminho planejado e o `compose.yaml` também.

O workflow de imagem lê o `docker-compose.yml` e o `dependabot.yml` cuida das atualizações.
""",
}

TOOLCHAIN_CANAL = """[toolchain]
channel = "1.100.1"
components = ["rustfmt", "clippy"]
profile = "minimal"
"""

SETUP_RUST_IGUAL = """name: setup-rust
description: Instala a toolchain padrão (ou a informada).

inputs:
  crate:
    description: Crate cujo target será cacheado.
    required: true
  toolchain:
    description: Toolchain Rust; o padrão acompanha rust-toolchain.toml.
    required: false
    default: "1.100.1"

runs:
  using: composite
  steps: []
"""

TESTES_RUST_IGUAL = """name: testes-rust
description: Toolchain pinada, lint e testes de um crate.

inputs:
  crate:
    description: Crate sob crates/.
    required: true
  toolchain:
    description: Toolchain; o padrão acompanha rust-toolchain.toml.
    required: false
    default: "1.100.1"

runs:
  using: composite
  steps: []
"""

SETUP_RUST_DIVERGENTE = SETUP_RUST_IGUAL.replace('default: "1.100.1"', 'default: "1.100.0"')

WORKFLOWS_TOOLCHAIN_IGUAL = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    ".github/actions/setup-rust/action.yml": SETUP_RUST_IGUAL,
    ".github/actions/testes-rust/action.yml": TESTES_RUST_IGUAL,
    "rust-toolchain.toml": TOOLCHAIN_CANAL,
    "planejamento-1.0.0/wyd-teste/pagina.md": "# Página\n\nSem citação de workflow.\n",
}

WORKFLOWS_TOOLCHAIN_DIVERGENTE = {
    ".github/workflows/ci.yml": WORKFLOWS_CI,
    ".github/actions/setup-rust/action.yml": SETUP_RUST_DIVERGENTE,
    ".github/actions/testes-rust/action.yml": TESTES_RUST_IGUAL,
    "rust-toolchain.toml": TOOLCHAIN_CANAL,
    "planejamento-1.0.0/wyd-teste/pagina.md": "# Página\n\nSem citação de workflow.\n",
}


# Ledger próprio do `wyd-ops`: o placar global não o soma, mas a §9 do status e o dashboard
# do sistema o medem separadamente.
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


INVENTARIO = {
    "planejamento-1.0.0/wyd-ops/docs/github-mapping.md": """# GitHub

## 7. Inventário

| Sistema | Páginas | Total |
|---|---:|---:|
| `wyd-db` | 1 | 40 |
| `wyd-admin` | 1 | 10 |
| `wyd-ops` | 1 | 6 |
| `wyd-client` | 1 | 4 |

## 8. Fim
""",
    "planejamento-1.0.0/status-planejamento.md": """# Status

## 3. Inventário

O status tem **60 páginas de issue** e **70 issues** no GitHub (40 `WYDDB`, 10 fatias, 10 lacunas e 10 `ADM`).
""",
    "planejamento-1.0.0/wyd-db/wyd-db-1.0.0.md": """# wyd-db

40 fatias no inventário.
""",
    "planejamento-1.0.0/wyd-admin/wyd-admin-1.0.0.md": """# wyd-admin

10 páginas de issue no inventário.
""",
    "planejamento-1.0.0/wyd-ops/wyd-ops-1.0.0.md": """# wyd-ops

6 fatias no inventário.
""",
    "planejamento-1.0.0/wyd-client/wyd-client-1.0.0.md": """# wyd-client

4 fatias no inventário.
""",
}

INVENTARIO_DASHBOARD_DIVERGENTE = {
    **INVENTARIO,
    "planejamento-1.0.0/wyd-db/wyd-db-1.0.0.md": """# wyd-db

41 fatias no inventário.
""",
}

INVENTARIO_STATUS_DIVERGENTE = {
    **INVENTARIO,
    "planejamento-1.0.0/status-planejamento.md": """# Status

## 3. Inventário

O status tem **61 páginas de issue**.
""",
}

INVENTARIO_SEM_PUBLICACAO = {
    **INVENTARIO,
    "planejamento-1.0.0/wyd-client/wyd-client-1.0.0.md": """# wyd-client

Dashboard sem contagem de issues.
""",
}

INVENTARIO_DECLARA_SEM_CONTAGEM = {
    **INVENTARIO_SEM_PUBLICACAO,
    "planejamento-1.0.0/wyd-client/wyd-client-1.0.0.md": """# wyd-client

Este dashboard não publica contagem de issues; o inventário §7 é a fonte.
""",
}


# Caminhos citados: as quatro raízes resolvem, e `crates/**` planejado depende do texto, não do
# prefixo.
CAMINHOS_OK = {
    "AGENTS.md": (
        "# Regras\n\n"
        "O crate é `crates/wyd-teste/src/lib.rs`; o plano é `wyd-teste/lacunas.md`.\n"
    ),
    "crates/wyd-teste/src/lib.rs": "",
    "planejamento-1.0.0/wyd-teste/lacunas.md": "**Estado:** aceito\n",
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

# Placeholder, pasta, caminho de outro projeto e árvore que o git ignora não são arquivo do
# repositório: não entram na medida.
CAMINHOS_IGNORADO = {
    # `crates/` precisa existir para a citação passar pelo filtro de árvore: sem ela, o
    # placeholder seria descartado pela raiz, não pela própria classe.
    "crates/wyd-teste/src/.gitkeep": "",
    "wyd-docs/docs/sistemas/wyd-teste/pagina.md": (
        "# Página\n\n"
        "Placeholder: `crates/wyd-teste/src/<nome>.rs`. Pasta: `crates/wyd-teste/src/`.\n\n"
        "Fora do repositório: `target/debug/wyd`, `deprecated/crates/velho/src/lib.rs`,\n"
        "`wyd-client/files/client/Item.bin` e `site/index.html`. Prosa: `foo/bar.md`.\n"
    ),
}

# Uma marca de ausência por trecho, para cada classe de declaração.
CAMINHOS_DECLARADO = {
    "crates/wyd-teste/src/.gitkeep": "",
    "wyd-docs/docs/sistemas/wyd-teste/pagina.md": (
        "# Página\n\n"
        "O arquivo `crates/wyd-teste/src/a.rs` está planejado.\n\n"
        "O arquivo `crates/wyd-teste/src/b.rs` está ausente.\n\n"
        "O arquivo `crates/wyd-teste/src/c.rs` não existe.\n"
    ),
}

# Data na própria frase da citação, anterior à medição do censo.
CAMINHOS_DATA_FRASE = {
    "crates/wyd-teste/src/.gitkeep": "",
    "planejamento-1.0.0/wyd-db/pendencias-de-fechamento.md": "Medido em 2026-11-27.\n",
    "wyd-docs/docs/sistemas/wyd-teste/pagina.md": (
        "# Página\n\nEm 2026-11-20 o seed era `crates/wyd-teste/src/antigo.rs`.\n"
    ),
}

# Política de pin: action de terceiro por SHA e imagem de terceiro por digest.
PINOS_OK = {
    ".github/workflows/ci.yml": """name: CI

on: [push]

jobs:
  pinos:
    name: política de pin
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
        with:
          persist-credentials: false
      - uses: ./.github/actions/docs-check
      - name: actionlint
        run: |
          docker run --rm \\
            rhysd/actionlint:1.7.12@sha256:b1934ee5f1c509618f2508e6eb47ee0d3520686341fec936f3b79331f9315667
""",
    ".github/actions/docs-check/action.yml": """name: docs-check
description: fixture do gate

runs:
  using: composite
  steps: []
""",
    "wyd-ops/wyd-docs.Dockerfile": (
        "FROM python:3.15-slim@sha256:08a4c22c92b79ec821a7ad49768480039ee5b7accac3955228e75366e30abc8e AS gate\n"
        "FROM gate AS build\n"
    ),
    "docker-compose.yml": """services:
  docs:
    image: ghcr.io/exemplo/wyd-docs:latest
  db:
    image: postgres:17@sha256:b1934ee5f1c509618f2508e6eb47ee0d3520686341fec936f3b79331f9315667
""",
}

PINOS_ACTION_POR_TAG = {
    **PINOS_OK,
    ".github/workflows/ci.yml": PINOS_OK[".github/workflows/ci.yml"].replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1", "actions/checkout@v4"
    ),
}

PINOS_IMAGEM_SEM_DIGEST = {
    **PINOS_OK,
    "wyd-ops/wyd-docs.Dockerfile": "FROM python:3.15-slim AS gate\nFROM gate AS build\n",
}

PINOS_WORKFLOW_SEM_DIGEST = {
    **PINOS_OK,
    ".github/workflows/ci.yml": PINOS_OK[".github/workflows/ci.yml"].replace(
        "rhysd/actionlint:1.7.12@sha256:b1934ee5f1c509618f2508e6eb47ee0d3520686341fec936f3b79331f9315667",
        "rhysd/actionlint:1.7.12",
    ),
}

CAMINHOS_ISENTO = {
    **CAMINHOS_OK,
    "planejamento-1.0.0/wyd-db/pendencias-de-fechamento.md": "Medido em 2026-11-27.\n",
    "wyd-docs/docs/sistemas/wyd-teste/pagina.md": (
        "# Página\n\n"
        "O arquivo `crates/wyd-teste/src/futuro.rs` está planejado para a próxima leva.\n\n"
        "## Lote (2026-11-24)\n\n"
        "Naquele lote a série estava em `crates/wyd-teste/src/retirado.rs`.\n"
    ),
}
