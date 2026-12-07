"""Gate anti-skip do aceite: o teste que não roda não pode passar.

A regra é de `docs/sistemas/wyd-db/guia-teste/gates-e-anti-skip.md`: **`SKIP` não é resultado**. Este
domínio é a versão executável de §2 daquela página e roda sem CI, sem banco e sem `cargo`: ele lê o
código do aceite como texto, do mesmo jeito que o `alvos` lê a documentação.

Cinco reprovações, quatro no caminho de aceite (`crates/wyd-db/tests/**/*.rs`):

1. **marcador de pulo** — `#[ignore]`, `SKIP` ou `skip!` no fonte do alvo. O teste existe e não roda;
2. **pulo silencioso por ambiente** — guarda `if env::var(...).is_err() { return; }` (ou `Ok(())`,
   `is_ok`, `is_none`). Ausência de ambiente vira verde falso; o correto é falhar nomeando a variável;
3. **variável proibida** — leitura de `env::var("DATABASE_URL")` no fonte do teste. A DSN do alvo tem
   nome próprio (`WYD_DB_TEST_URL`/`WYD_DB_TEST_DSN`, `RNF-DB-013`) e o nome errado esconde qual
   ambiente faltou; citar o nome em comentário ou em mensagem de `assert` não é ler a variável;
4. **matriz quebrada** — linha `CAP-nn` sem cenário ou sem alvo, e alvo da tabela de `tests/index.md`
   §2 que a matriz não cita. A isenção é da página dona: `reversibilidade_pg` só fica fora porque a
   matriz escreve que ele **não tem linha de `CAP` própria**; a frase é lida da matriz, não fixada aqui;
5. **marcador de pulo fora do aceite** — `#[ignore]` em qualquer `.rs` de `crates/` fora de
   `crates/wyd-db/tests`. O teste que não roda não pode passar em crate nenhum; paridade que
   depende de dado local é ferramenta executável, não `#[ignore]`. Só a linha que **começa** com o
   atributo conta: comentário que cita o marcador para explicá-lo não é pulo.

O que o gate **não** faz: não executa teste, não mede cobertura e não decide limiar — isso é do alvo.
Ele também não conta marcador em documentação: a página pode citar `#[ignore]` para explicar a regra, e
por isso o scan fica restrito ao fonte Rust do aceite.

O que ele deixa de contar vai para `--details`: arquivo lido, alvo isento com a frase que o isenta.
Vive em `wyd-docs/` porque `planejamento-0.1.0/` é documentação e não aceita executável (AGENTS §5.6).

Uso:
    uv run --project wyd-ops wyd-ops gate check antiskip --root .
"""

from __future__ import annotations

import re
from typing import NamedTuple

from ..model import CheckResult
from ..workspace import Workspace

ACEITE = "crates/wyd-db/tests"
CRATES = "crates"
CARGO = "crates/wyd-db/Cargo.toml"
MATRIZ = "planejamento-0.1.0/wyd-db/specs/regras/capacidades.md"
INDICE = "planejamento-0.1.0/wyd-db/specs/index.md"
DSN = "WYD_DB_TEST_URL"

# Marcadores de pulo. `#[ignore]` aparece em duas grafias no Rust (`#[ignore]` e `#[ignore = "..."]`).
IGNORE_RE = re.compile(r"#\[ignore\b")
# Fora do aceite o atributo só conta no começo da linha: a documentação pode citá-lo sem pular nada.
IGNORE_INICIO_RE = re.compile(r"^\s*#\[ignore\b")
SKIP_RE = re.compile(r"\b(?:SKIP|skip!)\b")
# A leitura, não a menção: comentário e mensagem de assert podem citar o nome proibido para explicá-lo.
PROIBIDA_RE = re.compile(r"env::var(?:_os)?\(\s*\"DATABASE_URL\"\s*\)")

# Guarda de ambiente que devolve sucesso em vez de falhar: é o "SKIP silencioso" de §1 da página.
GUARDA_RE = re.compile(
    r"if\s+(?:[a-z_]+::)*env::var(?:_os)?\([^)]*\)\s*\.\s*(?:is_err|is_ok|is_none)\(\)\s*"
    r"\{(?P<corpo>[^{}]{0,300})\}",
    re.DOTALL,
)
SUCESSO_RE = re.compile(r"\b(?:return\s*;|return\s+Ok\(\(\)\)|Ok\(\(\)\)\s*$)", re.MULTILINE)

CAP_RE = re.compile(r"^\|\s*`(CAP-\d+)`")
ALVO_NO_INDICE_RE = re.compile(r"^\|\s*`([a-z][a-z0-9_]+)`\s*\|\s*`([^`]+\.rs)`")


class Achado(NamedTuple):
    arquivo: str
    linha: int
    motivo: str


class Erro(Exception):
    """Fonte do aceite ou página dona ilegível; o gate não inventa resultado."""


def _linha(texto: str, posicao: int) -> int:
    return texto.count("\n", 0, posicao) + 1


def fontes(ws: Workspace) -> list[tuple[str, str]]:
    """Todo `.rs` do aceite, com o caminho relativo à raiz."""
    base = ws.root / ACEITE
    if not ws.is_dir(base):
        raise Erro(f"pasta ausente: {ACEITE}")
    return [
        (caminho.relative_to(ws.root).as_posix(), ws.read(caminho))
        for caminho in ws.files(base, "*.rs")
        if caminho.is_file()
    ]


def ignores_fora_do_aceite(ws: Workspace) -> list[tuple[str, int]]:
    """(arquivo, linha) de cada `#[ignore]` em `crates/` fora do caminho de aceite."""
    base = ws.root / CRATES
    if not ws.is_dir(base):
        raise Erro(f"pasta ausente: {CRATES}")
    achados: list[tuple[str, int]] = []
    for caminho in ws.files(base, "*.rs"):
        if not caminho.is_file():
            continue
        relativo = caminho.relative_to(ws.root).as_posix()
        if relativo.startswith(ACEITE + "/"):
            continue
        for numero, linha in enumerate(ws.read(caminho).splitlines(), start=1):
            if IGNORE_INICIO_RE.match(linha):
                achados.append((relativo, numero))
    return achados


def marcadores(texto: str) -> list[tuple[int, str]]:
    """(linha, motivo) dos marcadores e guardas de pulo no fonte de um alvo."""
    achados: list[tuple[int, str]] = []
    for numero, linha in enumerate(texto.splitlines(), start=1):
        if IGNORE_RE.search(linha):
            achados.append((numero, "`#[ignore]` no caminho de aceite"))
        elif SKIP_RE.search(linha):
            achados.append((numero, "marcador `SKIP`/`skip!` no caminho de aceite"))
        elif PROIBIDA_RE.search(linha):
            achados.append((numero, "lê `DATABASE_URL`; a DSN de teste tem nome próprio"))
    for guarda in GUARDA_RE.finditer(texto):
        if SUCESSO_RE.search(guarda.group("corpo")):
            achados.append(
                (
                    _linha(texto, guarda.start()),
                    "pulo silencioso: guarda de ambiente devolve sucesso em vez de falhar",
                )
            )
    return achados


def celulas(linha: str) -> list[str]:
    return [celula.strip() for celula in linha.strip().strip("|").split("|")]


def linhas_da_matriz(texto: str) -> list[tuple[str, list[str]]]:
    """(linha, células) de cada `CAP-nn` da matriz."""
    return [
        (numero, celulas(linha))
        for numero, linha in enumerate(texto.splitlines(), start=1)
        if CAP_RE.match(linha)
    ]


def alvos_do_indice(texto: str) -> dict[str, str]:
    """Alvo → arquivo declarado na tabela de `tests/index.md` §2."""
    alvos: dict[str, str] = {}
    for linha in texto.splitlines():
        achado = ALVO_NO_INDICE_RE.match(linha)
        if achado:
            alvos[achado.group(1)] = achado.group(2)
    return alvos


def alvos_da_matriz(linhas: list[tuple[str, list[str]]]) -> set[str]:
    """Alvos nomeados na última célula das linhas `CAP-nn` (`página` · `alvo`)."""
    alvos: set[str] = set()
    for _, coluna in linhas:
        if len(coluna) < 5:
            continue
        achado = re.search(r"·\s*`?([a-z][a-z0-9_]+)`?", coluna[-1])
        if achado:
            alvos.add(achado.group(1))
    return alvos


def isento_no_dono(texto: str, alvo: str) -> str | None:
    """A frase da matriz que dispensa o alvo de ter linha própria de `CAP`, se existir."""
    achado = re.search(rf"`{re.escape(alvo)}`\s+não tem linha de\s+`CAP`", texto)
    if not achado:
        return None
    return achado.group(0)


def run(ws: Workspace) -> CheckResult:
    for caminho in (MATRIZ, INDICE, CARGO):
        if not (ws.root / caminho).is_file():
            return CheckResult("antiskip", False, f"arquivo ausente: {caminho}")
    try:
        fontes_lidas = fontes(ws)
        ignores = ignores_fora_do_aceite(ws)
    except Erro as erro:
        return CheckResult("antiskip", False, str(erro))
    matrix = ws.read(ws.root / MATRIZ)
    indice = ws.read(ws.root / INDICE)
    cargo = ws.read(ws.root / CARGO)

    problemas: list[str] = []
    detalhes: list[str] = []

    for caminho, texto in fontes_lidas:
        for linha, motivo in marcadores(texto):
            problemas.append(f"{caminho}:{linha}: {motivo}")
        detalhes.append(f"lido {caminho} ({len(texto.splitlines())} linha(s))")

    for caminho, linha in ignores:
        problemas.append(
            f"{caminho}:{linha}: `#[ignore]` fora do aceite; o teste que não roda não pode passar"
        )
    detalhes.append(f"{CRATES}/: {len(ignores)} `#[ignore]` fora do aceite")

    linhas = linhas_da_matriz(matrix)
    if not linhas:
        problemas.append(f"{MATRIZ}: nenhuma linha `CAP-nn` encontrada")
    for numero, coluna in linhas:
        if len(coluna) < 5:
            problemas.append(f"{MATRIZ}:{numero}: linha `{coluna[0]}` com menos de 5 colunas")
            continue
        if not coluna[2].strip("` "):
            problemas.append(f"{MATRIZ}:{numero}: {coluna[0]} sem cenário")
        if "·" not in coluna[-1] or not coluna[-1].split("·")[-1].strip("` "):
            problemas.append(f"{MATRIZ}:{numero}: {coluna[0]} sem alvo")

    do_indice = alvos_do_indice(indice)
    da_matriz = alvos_da_matriz(linhas)
    if not do_indice:
        problemas.append(f"{INDICE} §2: tabela de alvos não encontrada")
    for alvo in sorted(do_indice):
        if alvo in da_matriz:
            continue
        frase = isento_no_dono(matrix, alvo)
        if frase:
            detalhes.append(f"isento `{alvo}`: a matriz escreve “{frase}”")
            continue
        problemas.append(f"{INDICE} §2: alvo `{alvo}` não é citado por nenhuma linha `CAP-nn` da matriz")

    alvos_cargo = set(re.findall(r'^\s*name\s*=\s*"([^"]+)"', cargo, re.MULTILINE))
    detalhes.append(
        f"{len(do_indice)} alvo(s) na tabela do índice, {len(da_matriz)} citado(s) na matriz, "
        f"{len(alvos_cargo)} `name =` no Cargo"
    )
    for alvo in sorted(da_matriz - set(do_indice)):
        problemas.append(f"{MATRIZ}: alvo `{alvo}` da matriz não está na tabela de {INDICE} §2")

    resumo = (
        f"{len(fontes_lidas)} fonte(s) do aceite varrido(s); "
        f"{len(linhas)} linha(s) `CAP-nn`; {len(do_indice)} alvo(s) no índice"
    )
    if problemas:
        return CheckResult("antiskip", False, resumo, problems=problemas, details=detalhes)
    return CheckResult("antiskip", True, resumo, details=detalhes)
