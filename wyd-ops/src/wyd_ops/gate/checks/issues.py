#!/usr/bin/env python3
r"""Gate de issues: o inventário de `github-mapping.md` §7 é o dono da contagem por sistema.

Medidas:

1. **Inventário §7** — linhas `| \`wyd-<sistema>\` | ... | N |` da tabela; a soma é o total de
   páginas de issue (112 em 2026-11-29, com `wyd-db` 40 e `wyd-admin` 10).
2. **Dashboards** — `N fatias`, `N issues do sistema` e `N páginas de issue` de cada
   `wyd-<sistema>-1.0.0.md` são comparados com a linha do sistema no inventário. O `wyd-ops`
   declara as 6 fatias e as 7 issues com `area/wyd-ops` (6 + a lacuna `OPS-04`) separadamente.
3. **Status** — a tabela de sistemas da §3 (`sim (N fatias)`, `sim (N páginas \`WYDDB-nnn\`)`), o
   total de páginas de issue, qualquer `**N issues**` do status e a composição `N WYDDB + N fatias +
   N lacunas + N ADM` são conferidos contra o inventário; o N capturado também fecha a soma da
   composição. Seções datadas a partir da §12 são registro histórico e não entram.

Número do GitHub que não tem fonte local (abertas/fechadas, board) não é medido aqui: a fonte é a
API e o texto declara a leitura. O que o gate mede é o inventário planejado e sua citação.

Uso:
    python -m gate check issues --root ..   # a partir de wyd-docs/
"""

from __future__ import annotations

import re
from pathlib import Path

from ..documentacao import PLANEJAMENTO
from ..model import CheckResult
from ..workspace import Workspace

MAPPING = "planejamento-1.0.0/wyd-ops/docs/github-mapping.md"
STATUS = "planejamento-1.0.0/status-planejamento.md"
NAO_PUBLICA_RE = re.compile(
    r"não publica(?: a)? contagem(?: de issues)?|sem contagem publicada",
    re.IGNORECASE,
)

_WS: Workspace | None = None


def _ws() -> Workspace:
    if _WS is None:
        raise RuntimeError("issues: Workspace não inicializado")
    return _WS


class Erro(Exception):
    """Falha de leitura que impede medir."""


def medir_mapa(raiz: Path) -> dict[str, int]:
    caminho = raiz / MAPPING
    if not _ws().exists(caminho):
        raise Erro(f"arquivo ausente: {caminho}")
    texto = _ws().read(caminho)
    inicio = texto.find("## 7.")
    fim = texto.find("## 8.", inicio) if inicio >= 0 else -1
    if inicio < 0 or fim <= inicio:
        raise Erro(f"{MAPPING}: seção §7 ausente")
    mapa: dict[str, int] = {}
    for linha in texto[inicio:fim].splitlines():
        celulas = [celula.strip() for celula in linha.strip().strip("|").split("|")]
        if len(celulas) < 3:
            continue
        achado = re.fullmatch(r"`(wyd-[a-z]+)`", celulas[0])
        if achado and celulas[-1].isdigit():
            mapa[achado.group(1)] = int(celulas[-1])
    if not mapa:
        raise Erro(f"{MAPPING} §7: tabela de inventário sem linhas de sistema")
    return mapa


def _checar_dashboards(
    raiz: Path,
    mapa: dict[str, int],
    publicados: set[str],
    declarados: set[str],
) -> tuple[list[str], list[str], int]:
    problemas: list[str] = []
    ok: list[str] = []
    citacoes = 0
    for caminho in sorted((raiz / PLANEJAMENTO).glob("*/wyd-*-1.0.0.md")):
        sistema = caminho.parent.name
        esperado = mapa.get(sistema)
        if esperado is None:
            continue
        relativo = caminho.relative_to(raiz).as_posix()
        for numero, linha in enumerate(_ws().read(caminho).splitlines(), start=1):
            for padrao in (
                re.compile(r"(\d+)\s+fatias"),
                re.compile(r"(\d+)\s+issues do sistema"),
                re.compile(r"(\d+)\s+páginas de issue"),
            ):
                for achado in padrao.finditer(linha):
                    citacoes += 1
                    citado = int(achado.group(1))
                    if citado != esperado:
                        problemas.append(
                            f"{relativo}:{numero}: cita {citado} issues/fatias de {sistema}, "
                            f"o inventário §7 mede {esperado}"
                        )
                    else:
                        publicados.add(sistema)
                        ok.append(f"{relativo}:{numero}: {citado} de {sistema}")
            if NAO_PUBLICA_RE.search(linha):
                declarados.add(sistema)
                ok.append(
                    f"{relativo}:{numero}: {sistema} declara que não publica contagem"
                )
    return problemas, ok, citacoes


def _checar_status(
    raiz: Path,
    mapa: dict[str, int],
    publicados: set[str],
    declarados: set[str],
) -> tuple[list[str], list[str], int]:
    caminho = raiz / STATUS
    if not _ws().exists(caminho):
        return [], [], 0
    total = sum(mapa.values())
    sem_db_admin = total - mapa.get("wyd-db", 0) - mapa.get("wyd-admin", 0)
    problemas: list[str] = []
    ok: list[str] = []
    citacoes = 0
    secao = ""
    for numero, linha in enumerate(_ws().read(caminho).splitlines(), start=1):
        if linha.startswith("## "):
            secao = linha
        # §12 em diante é o registro datado da publicação; não é contagem corrente.
        if secao.startswith(("## 12.", "## 13.", "## 14.")):
            continue
        celulas = [celula.strip() for celula in linha.strip().strip("|").split("|")]
        if len(celulas) == 5:
            achado = re.fullmatch(r"`?(wyd-[a-z]+)`?", celulas[0])
            if achado and achado.group(1) in mapa:
                sistema = achado.group(1)
                for padrao in (
                    re.compile(r"\((\d+)\s+fatias\b"),
                    re.compile(r"\((\d+)\s+páginas `WYDDB-nnn`\)"),
                ):
                    medida = padrao.search(celulas[2])
                    if medida:
                        citacoes += 1
                        citado = int(medida.group(1))
                        if citado != mapa[sistema]:
                            problemas.append(
                                f"{STATUS}:{numero}: {sistema} cita {citado} fatias/páginas, "
                                f"o inventário §7 mede {mapa[sistema]}"
                            )
                        else:
                            publicados.add(sistema)
                            ok.append(f"{STATUS}:{numero}: {citado} de {sistema}")
                if NAO_PUBLICA_RE.search(linha):
                    declarados.add(sistema)
                    ok.append(
                        f"{STATUS}:{numero}: {sistema} declara que não publica contagem"
                    )
        if NAO_PUBLICA_RE.search(linha):
            for nome in mapa:
                if re.search(rf"`?{re.escape(nome)}`?", linha) and nome not in declarados:
                    declarados.add(nome)
                    ok.append(
                        f"{STATUS}:{numero}: {nome} declara que não publica contagem"
                    )
        if "páginas de issue" in linha:
            achado = re.search(r"\*\*(\d+)\s+páginas de issue\*\*", linha)
            if achado:
                citacoes += 1
                if int(achado.group(1)) != total:
                    problemas.append(
                        f"{STATUS}:{numero}: cita {achado.group(1)} páginas de issue, "
                        f"o inventário §7 soma {total}"
                    )
                else:
                    ok.append(f"{STATUS}:{numero}: {total} páginas de issue")
        total_achado = re.search(r"\*\*(\d+)\s+issues\*\*", linha)
        if total_achado:
            citacoes += 1
            total_citado = int(total_achado.group(1))
            partes = (
                re.search(r"(\d+)\s+`WYDDB`", linha),
                re.search(r"(\d+)\s+fatias", linha),
                re.search(r"(\d+)\s+lacunas", linha),
                re.search(r"(\d+)\s+`ADM`", linha),
            )
            if all(partes):
                wy, fatias, lacunas, adm = (int(p.group(1)) for p in partes if p)
                citacoes += 4
                esperado = (
                    mapa.get("wyd-db", 0),
                    sem_db_admin,
                    mapa.get("wyd-admin", 0),
                )
                if (wy, fatias, adm) != esperado:
                    problemas.append(
                        f"{STATUS}:{numero}: composição {wy} WYDDB + {fatias} fatias + "
                        f"{adm} ADM diverge do inventário {esperado[0]} + {esperado[1]} + "
                        f"{esperado[2]}"
                    )
                elif wy + fatias + lacunas + adm != total_citado:
                    problemas.append(
                        f"{STATUS}:{numero}: composição {wy} + {fatias} + {lacunas} + "
                        f"{adm} = {wy + fatias + lacunas + adm}, mas o total citado é "
                        f"{total_citado}"
                    )
                else:
                    ok.append(
                        f"{STATUS}:{numero}: composição {wy} + {fatias} + {lacunas} + "
                        f"{adm} = {total_citado}"
                    )
                if total_citado != total + lacunas:
                    problemas.append(
                        f"{STATUS}:{numero}: cita {total_citado} issues no GitHub, "
                        f"o inventário §7 ({total}) + {lacunas} lacunas soma {total + lacunas}"
                    )
                else:
                    ok.append(f"{STATUS}:{numero}: {total + lacunas} issues no GitHub")
            else:
                problemas.append(
                    f"{STATUS}:{numero}: cita {total_citado} issues, mas não declara a "
                    f"composição WYDDB + fatias + lacunas + ADM para conferir"
                )
    return problemas, ok, citacoes


def run(ws: Workspace) -> CheckResult:
    global _WS
    _WS = ws
    raiz = ws.root
    try:
        mapa = medir_mapa(raiz)
    except Erro as erro:
        return CheckResult("issues", False, str(erro))
    publicados: set[str] = set()
    declarados: set[str] = set()
    problemas, ok, citacoes = _checar_dashboards(raiz, mapa, publicados, declarados)
    achados, oks, citacoes_status = _checar_status(raiz, mapa, publicados, declarados)
    problemas += achados
    ok += oks
    citacoes += citacoes_status
    for sistema in sorted(mapa):
        if sistema not in publicados and sistema not in declarados:
            problemas.append(
                f"{MAPPING} §7: {sistema} não publica a contagem em dashboard/status "
                "nem declara explicitamente que não publica contagem"
            )
    total = sum(mapa.values())
    resumo = (
        f"{total} páginas de issue em {len(mapa)} sistemas; "
        f"{total - mapa.get('wyd-db', 0) - mapa.get('wyd-admin', 0)} fatias, "
        f"{mapa.get('wyd-db', 0)} WYDDB e {mapa.get('wyd-admin', 0)} ADM; "
        f"{citacoes} citação(ões) conferida(s)"
    )
    if problemas:
        return CheckResult("issues", False, resumo, problems=problemas, details=ok)
    return CheckResult("issues", True, resumo, details=ok)
