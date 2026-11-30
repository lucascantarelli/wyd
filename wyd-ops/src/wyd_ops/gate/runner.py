"""Orquestração dos domínios.

Os domínios não dependem uns dos outros depois que o site existe: cada um lê a mesma árvore e
devolve o próprio veredito. Eles são CPU-bound (varredura e regex sobre a árvore inteira), então
threads só disputariam a GIL — o paralelismo é por processo: um `python -m wyd_ops.gate.worker`
por domínio, com o resultado em JSON.

`WYD_OPS_JOBS` fixa o paralelismo; sem ele, o padrão é o número de CPUs limitado a seis. Com
`--jobs 1` tudo roda no processo atual, útil para depurar um domínio.
"""

from __future__ import annotations

import asyncio
import json
import os
import sys
import time
from pathlib import Path

from ..console import log
from .model import CheckResult
from .registry import DOMINIOS
from .workspace import Workspace

PADRAO_JOBS = int(os.environ.get("WYD_OPS_JOBS", "0") or 0)
MAX_JOBS = 4
# Domínios em adoção, separados por vírgula: rodam, imprimem os problemas e não derrubam o gate.
AVISO_ENV = "WYD_GATE_AVISO"


def _marcar_aviso(resultados: list[CheckResult]) -> list[CheckResult]:
    """Aplica o modo aviso depois da execução: a regra não sabe que está sendo comparada."""
    avisos = {nome.strip() for nome in os.environ.get(AVISO_ENV, "").split(",") if nome.strip()}
    for resultado in resultados:
        if resultado.domain in avisos:
            resultado.aviso = True
    return resultados


def jobs_padrao() -> int:
    """Paralelismo padrão: um processo por domínio, limitado para não saturar a máquina."""
    if PADRAO_JOBS > 0:
        return PADRAO_JOBS
    return max(2, min(MAX_JOBS, os.cpu_count() or 2))


def _sincrono(nome: str, ws: Workspace, site: Path | None) -> CheckResult:
    inicio = time.perf_counter()
    try:
        resultado = DOMINIOS[nome].regra(ws, site)
    except (SystemExit, Exception) as erro:
        resultado = CheckResult(nome, False, f"erro ao executar: {erro}")
    resultado.duration_ms = int((time.perf_counter() - inicio) * 1000)
    return resultado


def _comando(nome: str, root: Path, site: Path | None) -> list[str]:
    comando = [sys.executable, "-m", "wyd_ops.gate.worker", nome, "--root", str(root)]
    if site is not None:
        comando += ["--site", str(site)]
    return comando


async def _em_processo(nome: str, root: Path, site: Path | None) -> CheckResult:
    inicio = time.perf_counter()
    processo = await asyncio.create_subprocess_exec(
        *_comando(nome, root, site),
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    saida, erro = await processo.communicate()
    duracao = int((time.perf_counter() - inicio) * 1000)
    try:
        dados = json.loads(saida.decode("utf-8", errors="replace"))
        return CheckResult(
            dados.get("domain", nome),
            bool(dados.get("ok")),
            dados.get("summary", ""),
            problems=list(dados.get("problems") or []),
            details=list(dados.get("details") or []),
            duration_ms=duracao,
        )
    except (ValueError, KeyError, TypeError):
        detalhe = (erro or saida or b"").decode("utf-8", errors="replace").strip()
        return CheckResult(
            nome,
            False,
            f"worker falhou: {detalhe.splitlines()[-1] if detalhe else 'sem saída'}",
            problems=[detalhe] if detalhe else [],
            duration_ms=duracao,
        )


async def executar(
    ws: Workspace,
    nomes: tuple[str, ...],
    site: Path | None = None,
    jobs: int | None = None,
) -> list[CheckResult]:
    """Executa os domínios preservando a ordem do registro, em processos paralelos."""
    limite = jobs or jobs_padrao()
    if limite <= 1:
        return _marcar_aviso([_sincrono(nome, ws, site) for nome in nomes])

    semaforo = asyncio.Semaphore(limite)

    async def com_limite(nome: str) -> CheckResult:
        async with semaforo:
            log().debug("▶ domínio %s", nome)
            resultado = await _em_processo(nome, ws.root, site)
            log().debug(
                "%s domínio %s em %d ms",
                "✔" if resultado.ok else "✖",
                nome,
                resultado.duration_ms,
            )
            return resultado

    return _marcar_aviso(list(await asyncio.gather(*(com_limite(nome) for nome in nomes))))


def executar_sincrono(
    ws: Workspace,
    nomes: tuple[str, ...],
    site: Path | None = None,
    jobs: int | None = None,
) -> list[CheckResult]:
    """Fachada para quem já está fora de um laço de eventos (Makefile, teste, CI)."""
    return asyncio.run(executar(ws, nomes, site, jobs))
