"""CLI única do `wyd-ops`.

Contrato:

- `gate fast` — checks nativos, sem MkDocs (ciclo curto do agente e do pre-push);
- `gate full` — monta o site, confere links e roda todos os domínios (CI e container);
- `gate check <domínio>...` — roda um ou mais domínios isolados;
- `docs build` — monta o site em `wyd-docs/site`.

Sem `--json`, a saída é humana (Rich), com uma linha por domínio. Com `--json`, o mesmo contrato em
JSON legível por agente. Problemas completos só com `--details`; falha sempre mostra contagem e uma
amostra curta.
"""

from __future__ import annotations

import asyncio
import json
import time
from pathlib import Path
from typing import Annotated

import typer

from . import __version__
from .config import Settings
from .console import configurar_log, erros, saida
from .docs.build import BuildResult, montar
from .gate.model import CheckResult
from .gate.registry import DOMINIOS, ORDEM, RAPIDO, selecionar
from .gate.runner import executar
from .gate.workspace import Workspace

app = typer.Typer(
    name="wyd-ops",
    help="Operação do WYD 1.0.0: gate de documentação e montagem do site.",
    no_args_is_help=True,
    add_completion=False,
    rich_markup_mode="rich",
)
gate_app = typer.Typer(help="Gate único de documentação.", no_args_is_help=True)
docs_app = typer.Typer(help="Montagem do site MkDocs 2.0.", no_args_is_help=True)
app.add_typer(gate_app, name="gate")
app.add_typer(docs_app, name="docs")

Raiz = Annotated[Path | None, typer.Option("--root", "-r", help="Raiz do repositório.")]
Json = Annotated[bool, typer.Option("--json", help="Saída JSON legível por agente.")]
Detalhes = Annotated[bool, typer.Option("--details", help="Inclui todos os problemas e detalhes.")]
Jobs = Annotated[int | None, typer.Option("--jobs", "-j", min=1, help="Domínios em paralelo.")]


@app.callback()
def principal(
    verbose: Annotated[bool, typer.Option("--verbose", "-v", help="Log de depuração.")] = False,
) -> None:
    """Configura o log uma vez por processo."""
    configurar_log(verbose)


@app.command("version")
def version() -> None:
    """Mostra a versão do CLI."""
    saida.print(f"wyd-ops {__version__}")


def _settings(root: Path | None) -> Settings:
    try:
        return Settings.de(root)
    except ValueError as erro:
        erros.print(f"❌  [falha]{erro}[/]")
        raise typer.Exit(2) from erro


def _imprimir(
    resultados: list[CheckResult], modo: str, detalhes: bool, parede_ms: int
) -> None:
    ok = all(resultado.aprovado for resultado in resultados)
    cor = "ok" if ok else "falha"
    icone = "✅" if ok else "❌"
    # A soma das durações não é o tempo do gate quando os domínios rodam em paralelo.
    saida.print(
        f"{icone}  gate: [{cor}]{'PASS' if ok else 'FAIL'}[/] "
        f"[fraco]({modo}, {parede_ms / 1000:.1f}s)[/]"
    )
    for resultado in resultados:
        estado = "AVISO" if resultado.aviso else ("PASS" if resultado.ok else "FAIL")
        cor_linha = "ok" if resultado.ok else ("aviso" if resultado.aviso else "falha")
        saida.print(
            f"   {resultado.domain:<11} [{cor_linha}]{estado:<4}[/] "
            f"{resultado.duration_ms / 1000:>6.1f}s  {resultado.summary}"
        )
        if resultado.problems:
            total = len(resultado.problems)
            saida.print(f"      [aviso]{total} problema(s)[/]; use --details para a lista")
            limite = None if detalhes else 5
            for problema in resultado.problems[:limite]:
                saida.print(f"      - {problema}")
            if limite is not None and total > limite:
                saida.print(f"      ... {total - limite} omitido(s)")
        if detalhes:
            for linha in resultado.details:
                saida.print(f"      {linha}")


def _json(resultados: list[CheckResult], modo: str, detalhes: bool, parede_ms: int) -> str:
    payload = {
        "ok": all(resultado.aprovado for resultado in resultados),
        "mode": modo,
        "duration_ms": parede_ms,
        "sum_ms": sum(resultado.duration_ms for resultado in resultados),
        "domains": [
            {
                "domain": resultado.domain,
                "ok": resultado.ok,
                "aviso": resultado.aviso,
                "summary": resultado.summary,
                "duration_ms": resultado.duration_ms,
                "problems": resultado.problems,
                **({"details": resultado.details} if detalhes else {}),
            }
            for resultado in resultados
        ],
    }
    return json.dumps(payload, ensure_ascii=False, indent=2)


async def _executar_gate(
    modo: str,
    nomes: tuple[str, ...],
    settings: Settings,
    jobs: int | None,
    site_entrada: Path | None = None,
) -> list[CheckResult]:
    ws = Workspace(settings.root)
    site = site_entrada or settings.site
    resultados: list[CheckResult] = []
    if modo == "full":
        build = await asyncio.to_thread(montar, settings)
        resultados.append(
            CheckResult(
                "build",
                build.ok,
                build.summary,
                problems=build.problems,
                duration_ms=build.duration_ms,
            )
        )
        if not build.ok:
            return resultados
    resultados.extend(await executar(ws, nomes, site, jobs))
    return resultados


def _rodar(
    modo: str,
    nomes: tuple[str, ...],
    root: Path | None,
    jobs: int | None,
    site: Path | None = None,
) -> tuple[list[CheckResult], int]:
    settings = _settings(root)
    inicio = time.perf_counter()
    resultados = asyncio.run(_executar_gate(modo, nomes, settings, jobs, site))
    return resultados, int((time.perf_counter() - inicio) * 1000)


def _final(
    resultados: list[CheckResult], modo: str, json_saida: bool, detalhes: bool, parede_ms: int
) -> None:
    ok = all(resultado.aprovado for resultado in resultados)
    if json_saida:
        print(_json(resultados, modo, detalhes, parede_ms))
    else:
        _imprimir(resultados, modo, detalhes, parede_ms)
    raise typer.Exit(0 if ok else 1)


@gate_app.command("fast")
def gate_fast(
    root: Raiz = None,
    json_saida: Json = False,
    detalhes: Detalhes = False,
    jobs: Jobs = None,
) -> None:
    """Roda os checks nativos, sem MkDocs e sem Docker."""
    resultados, parede = _rodar("fast", RAPIDO, root, jobs)
    _final(resultados, "fast", json_saida, detalhes, parede)


@gate_app.command("full")
def gate_full(
    root: Raiz = None,
    json_saida: Json = False,
    detalhes: Detalhes = False,
    jobs: Jobs = None,
) -> None:
    """Monta o site, confere os links e roda todos os domínios."""
    resultados, parede = _rodar("full", ORDEM, root, jobs)
    _final(resultados, "full", json_saida, detalhes, parede)


@gate_app.command("check")
def gate_check(
    domains: Annotated[list[str], typer.Argument(help="Domínios: " + ", ".join(ORDEM))],
    root: Raiz = None,
    json_saida: Json = False,
    detalhes: Detalhes = False,
    jobs: Jobs = None,
    site: Annotated[Path | None, typer.Option("--site", help="Site gerado (domínio links).")] = None,
) -> None:
    """Roda um ou mais domínios isolados."""
    try:
        nomes = selecionar(domains)
    except ValueError as erro:
        erros.print(f"❌  [falha]{erro}[/]")
        raise typer.Exit(2) from erro
    resultados, parede = _rodar("check", nomes, root, jobs, site)
    _final(resultados, "check", json_saida, detalhes, parede)


@gate_app.command("list")
def gate_list() -> None:
    """Lista os domínios disponíveis e o que cada um verifica."""
    for nome in ORDEM:
        dominio = DOMINIOS[nome]
        marca = "🔗" if dominio.precisa_site else "🧩"
        saida.print(f"  {marca} [titulo]{nome:<12}[/] {dominio.titulo}")


def _mostrar_build(resultado: BuildResult, json_saida: bool, detalhes: bool) -> None:
    if json_saida:
        print(
            json.dumps(
                {
                    "ok": resultado.ok,
                    "pages": resultado.pages,
                    "redirects": resultado.redirects,
                    "duration_ms": resultado.duration_ms,
                    "summary": resultado.summary,
                    "problems": resultado.problems,
                },
                ensure_ascii=False,
                indent=2,
            )
        )
    else:
        icone = "✅" if resultado.ok else "❌"
        cor = "ok" if resultado.ok else "falha"
        saida.print(
            f"{icone}  docs: [{cor}]{'PASS' if resultado.ok else 'FAIL'}[/] "
            f"[fraco]({resultado.duration_ms / 1000:.1f}s)[/] {resultado.summary}"
        )
        for problema in resultado.problems if detalhes else resultado.problems[:5]:
            saida.print(f"   - {problema}")


@docs_app.command("build")
def docs_build(
    root: Raiz = None,
    json_saida: Json = False,
    detalhes: Detalhes = False,
) -> None:
    """Monta e publica o site em `wyd-docs/site`."""
    settings = _settings(root)
    inicio = time.perf_counter()
    resultado = asyncio.run(asyncio.to_thread(montar, settings))
    resultado.duration_ms = resultado.duration_ms or int((time.perf_counter() - inicio) * 1000)
    _mostrar_build(resultado, json_saida, detalhes)
    raise typer.Exit(0 if resultado.ok else 1)


@docs_app.command("pages")
def docs_pages(root: Raiz = None) -> None:
    """Conta as páginas publicadas por sistema."""
    settings = _settings(root)
    total = 0
    for base in sorted(p for p in settings.planning.glob("*/docs") if p.is_dir()):
        quantidade = sum(1 for _ in base.rglob("*.md"))
        total += quantidade
        saida.print(f"  📄 [titulo]{base.parent.name:<14}[/] {quantidade:>4}")
    proprias = sum(1 for _ in settings.content.rglob("*.md"))
    total += proprias
    saida.print(f"  🏠 [titulo]{'páginas do site':<14}[/] {proprias:>4}")
    saida.print(f"  Σ  [ok]{total} páginas[/]")


def main() -> None:
    """Entrada compatível com `python -m wyd_ops.cli`."""
    app()


if __name__ == "__main__":
    main()
