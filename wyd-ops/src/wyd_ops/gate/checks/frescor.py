"""Gate de frescor: a premissa "não existe código" precisa de um grep datado no próprio item.

A pauta canônica tem duas formas de premissa:

1. Itens de execução (`LPRT-03`, `LPRT-06`, `LCLI-03`, `LNET-01`, `A11`, `A20`, `M21`): cada seção
   `### ID` declara

       **Frescor (AAAA-MM-DD):** `grep ...` / `test ...` / `find ...` = resultado

2. Tabela da §4.1: cada linha de premissa carrega a **própria** data `(AAAA-MM-DD)` junto do
   comando; a data do cabeçalho não vale para as linhas.

3. Tabela da §8.2: cada linha `ORG-nn` de árvore carrega a mesma data por linha.

O check reprova item/linha sem a data, sem comando verificável, com data no futuro ou com data
além de `VALIDADE_DIAS`. A data não é decoração: ela obriga a repetir a medição antes de a pauta
ser usada como fonte de decisão.
"""

from __future__ import annotations

import re
from datetime import UTC, date, datetime

from ..model import CheckResult
from ..workspace import Workspace

PAUTA = "planejamento-0.1.0/wyd-ops/docs/pauta-de-decisoes-pendentes.md"
ITENS = ("LPRT-03", "LPRT-06", "LCLI-03", "LNET-01", "A11", "A20", "M21")
FRESCOR_RE = re.compile(r"\*\*Frescor \((\d{4}-\d{2}-\d{2})\):\*\*([^\n]*)")
COMANDO_RE = re.compile(r"\b(grep|test|find|git|rg|Select-String)\b")
DATA_NA_LINHA_RE = re.compile(r"\((\d{4}-\d{2}-\d{2})\)")
VALIDADE_DIAS = 30


def _secao(texto: str, item: str) -> str:
    """Trecho do item até o próximo cabeçalho de mesma ou maior hierarquia."""
    padrao = re.compile(rf"^### {re.escape(item)}\s*$.*?(?=^### |^## |\Z)", re.M | re.S)
    achado = padrao.search(texto)
    return achado.group(0) if achado else ""


def _linhas_premissas(texto: str) -> list[list[str]]:
    """Linhas de dados da tabela da §4.1 (sem cabeçalho nem separador)."""
    inicio = texto.find("## 4.1")
    if inicio < 0:
        return []
    fim = texto.find("\n## ", inicio + len("## 4.1"))
    trecho = texto[inicio : fim if fim >= 0 else len(texto)]
    linhas: list[list[str]] = []
    for bruta in trecho.splitlines():
        if not bruta.lstrip().startswith("|"):
            continue
        celulas = [celula.strip() for celula in bruta.strip().strip("|").split("|")]
        if len(celulas) < 3:
            continue
        if celulas[0].lower() == "item":
            continue
        if all(set(celula) <= set("-: ") for celula in celulas):
            continue
        linhas.append(celulas)
    return linhas


def _linhas_org(texto: str) -> list[tuple[str, str]]:
    """Linhas `ORG-nn` da §8.2, com o texto inteiro para a checagem de data e comando."""
    inicio = texto.find("## 8.")
    if inicio < 0:
        return []
    fim = texto.find("\n## ", inicio + len("## 8."))
    trecho = texto[inicio : fim if fim >= 0 else len(texto)]
    achados: list[tuple[str, str]] = []
    for linha in trecho.splitlines():
        achado = re.match(r"^\|\s*`(ORG-\d{2})`\s*\|", linha)
        if achado:
            achados.append((achado.group(1), linha))
    return achados


def _data(rotulo: str, bruto: str, problemas: list[str]) -> date | None:
    """Data `(AAAA-MM-DD)` válida do texto, ou problema registrado."""
    try:
        return date.fromisoformat(bruto)
    except ValueError:
        problemas.append(f"{rotulo}: data de frescor inválida `{bruto}`")
        return None


def _validade(rotulo: str, data: date, hoje: date, problemas: list[str], detalhes: list[str]) -> None:
    dias = (hoje - data).days
    if dias < 0:
        problemas.append(f"{rotulo}: frescor {data} está no futuro")
    elif dias > VALIDADE_DIAS:
        problemas.append(f"{rotulo}: frescor {data} tem {dias} dias; limite {VALIDADE_DIAS}; repita o grep")
    detalhes.append(f"{rotulo}: {data} ({dias} dia(s))")


def run(ws: Workspace) -> CheckResult:
    caminho = ws.root / PAUTA
    if not caminho.is_file():
        return CheckResult(
            "frescor",
            False,
            "pauta canônica ausente",
            problems=[f"{PAUTA}: ausente"],
        )
    texto = ws.read(caminho)
    problemas: list[str] = []
    detalhes: list[str] = []
    if "## 4.1 Frescor" not in texto:
        problemas.append(f"{PAUTA}: falta a seção `## 4.1 Frescor`")

    # Datas do repo são UTC; o fuso local pode estar um dia atrás e marcar o frescor de hoje
    # como "futuro".
    hoje = datetime.now(UTC).date()

    # 1. Itens de execução: `**Frescor (data):**` dentro da própria seção.
    for item in ITENS:
        trecho = _secao(texto, item)
        if not trecho:
            problemas.append(f"{item}: seção ausente na pauta")
            continue
        achado = FRESCOR_RE.search(trecho)
        if not achado:
            problemas.append(f"{item}: falta `**Frescor (AAAA-MM-DD):**` com o grep no próprio item")
            continue
        data = _data(item, achado.group(1), problemas)
        if data is None:
            continue
        _validade(item, data, hoje, problemas, detalhes)
        if not COMANDO_RE.search(achado.group(2)):
            problemas.append(f"{item}: frescor sem comando verificável (`grep`/`test`/`find`/`git`)")

    # 2. Tabela da §4.1: cada premissa carrega a própria data e o comando.
    premissas = _linhas_premissas(texto)
    if not premissas:
        problemas.append(f"{PAUTA}: §4.1 sem linhas de premissa")
    for celulas in premissas:
        rotulo = celulas[0].replace("`", "").replace("*", "").strip()
        linha = " | ".join(celulas)
        achado = DATA_NA_LINHA_RE.search(linha)
        if not achado:
            problemas.append(f"{rotulo}: premissa da §4.1 sem data `(AAAA-MM-DD)` na própria linha")
            continue
        if not COMANDO_RE.search(linha):
            problemas.append(f"{rotulo}: premissa da §4.1 sem comando verificável")
            continue
        data = _data(rotulo, achado.group(1), problemas)
        if data is None:
            continue
        _validade(rotulo, data, hoje, problemas, detalhes)

    # 3. Tabela da §8.2: cada linha ORG carrega a própria data e o comando.
    org = _linhas_org(texto)
    if not org:
        problemas.append(f"{PAUTA}: §8.2 sem linhas `ORG-nn`")
    for rotulo, linha in org:
        achado = DATA_NA_LINHA_RE.search(linha)
        if not achado:
            problemas.append(f"{rotulo}: linha da §8.2 sem data `(AAAA-MM-DD)`")
            continue
        if not COMANDO_RE.search(linha):
            problemas.append(f"{rotulo}: linha da §8.2 sem comando verificável")
            continue
        data = _data(rotulo, achado.group(1), problemas)
        if data is not None:
            _validade(rotulo, data, hoje, problemas, detalhes)

    resumo = (
        f"{len(ITENS)} item(ns) de execução + {len(premissas)} premissa(s) da §4.1 + "
        f"{len(org)} linha(s) da §8.2 com frescor datado; limite {VALIDADE_DIAS} dias"
    )
    if problemas:
        return CheckResult("frescor", False, resumo, problems=problemas, details=detalhes)
    return CheckResult("frescor", True, resumo, details=detalhes)
