"""CLI única do `wyd-ops`.

Contrato:

- `gate fast` — checks nativos, sem build do site (ciclo curto do agente e do pre-push);
- `gate full` — monta o site, confere links e roda todos os domínios (CI e container);
- `gate check <domínio>...` — roda um ou mais domínios isolados;
- `docs build` — monta o site em `wyd-docs/site`;
- `pr metadata` — rótulo de área e de tamanho do PR e marco herdado da issue que ele fecha;
- `issue status` — sequência `proposta → aceita → em-andamento → em-revisao` e espelho no Project;
- `labels drift` — confere cor, descrição e uso do catálogo de `AREAS` contra as labels do GitHub, só
  leitura e fora do gate (que roda sem rede e sem token).

Sem `--json`, a saída é humana (Rich), com uma linha por domínio. Com `--json`, o mesmo contrato em
JSON legível por agente. Problemas completos só com `--details`; falha sempre mostra contagem e uma
amostra curta.
"""

from __future__ import annotations

import asyncio
import json
import os
import time
from pathlib import Path
from typing import Annotated

import typer
from rich.markup import escape

from . import __version__
from .config import Settings
from .console import configurar_log, erros, saida
from .docs.build import BuildResult, montar
from .gate import prova
from .gate.model import CheckResult
from .gate.registry import DOMINIOS, ORDEM, RAPIDO, selecionar
from .gate.runner import executar
from .gate.workspace import Workspace
from .github import GitHubErro
from .issue import status as issue_status
from .labels import drift as labels_drift
from .pr import metadata as pr_metadata

app = typer.Typer(
    name="wyd-ops",
    help="Operação do WYD 0.1.0: gate de documentação e montagem do site.",
    no_args_is_help=True,
    add_completion=False,
    rich_markup_mode="rich",
)
gate_app = typer.Typer(help="Gate único de documentação.", no_args_is_help=True)
docs_app = typer.Typer(help="Montagem do site Zensical.", no_args_is_help=True)
pr_app = typer.Typer(help="Metadados de pull request.", no_args_is_help=True)
issue_app = typer.Typer(help="Estado das issues.", no_args_is_help=True)
labels_app = typer.Typer(help="Catálogo de rótulos × GitHub.", no_args_is_help=True)
app.add_typer(gate_app, name="gate")
app.add_typer(docs_app, name="docs")
app.add_typer(pr_app, name="pr")
app.add_typer(issue_app, name="issue")
app.add_typer(labels_app, name="labels")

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
        erros.print(f"❌  [falha]{escape(str(erro))}[/]")
        raise typer.Exit(2) from erro


def _imprimir(resultados: list[CheckResult], modo: str, detalhes: bool, parede_ms: int) -> None:
    ok = all(resultado.aprovado for resultado in resultados)
    cor = "ok" if ok else "falha"
    icone = "✅" if ok else "❌"
    # A soma das durações não é o tempo do gate quando os domínios rodam em paralelo.
    saida.print(
        f"{icone}  gate: [{cor}]{'PASS' if ok else 'FAIL'}[/] [fraco]({modo}, {parede_ms / 1000:.1f}s)[/]"
    )
    for resultado in resultados:
        estado = "AVISO" if resultado.aviso else ("PASS" if resultado.ok else "FAIL")
        cor_linha = "ok" if resultado.ok else ("aviso" if resultado.aviso else "falha")
        saida.print(
            f"   {resultado.domain:<11} [{cor_linha}]{estado:<4}[/] "
            f"{resultado.duration_ms / 1000:>6.1f}s  {escape(resultado.summary)}"
        )
        if resultado.problems:
            total = len(resultado.problems)
            saida.print(f"      [aviso]{total} problema(s)[/]; use --details para a lista")
            limite = None if detalhes else 5
            for problema in resultado.problems[:limite]:
                saida.print(f"      - {escape(problema)}")
            if limite is not None and total > limite:
                saida.print(f"      ... {total - limite} omitido(s)")
        if detalhes:
            for linha in resultado.details:
                saida.print(f"      {escape(linha)}")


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
    """Roda os checks nativos, sem build do site e sem Docker."""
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
        erros.print(f"❌  [falha]{escape(str(erro))}[/]")
        raise typer.Exit(2) from erro
    resultados, parede = _rodar("check", nomes, root, jobs, site)
    _final(resultados, "check", json_saida, detalhes, parede)


@gate_app.command("prova")
def gate_prova(root: Raiz = None) -> None:
    """Prova que o domínio `testes` reprova: perturba cada citação e restaura."""
    settings = _settings(root)
    falhas = prova.executar(settings.root)
    if falhas:
        erros.print(f"❌  [falha]prova: {falhas} falha(s)[/]")
        raise typer.Exit(1)
    saida.print("✅  [ok]prova: todas as perturbações reprovaram e a árvore voltou a passar[/]")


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
            f"[fraco]({resultado.duration_ms / 1000:.1f}s)[/] {escape(resultado.summary)}"
        )
        for problema in resultado.problems if detalhes else resultado.problems[:5]:
            saida.print(f"   - {escape(problema)}")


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
        saida.print(f"  📄 [titulo]{escape(base.parent.name):<14}[/] {quantidade:>4}")
    proprias = sum(1 for _ in settings.content.rglob("*.md"))
    total += proprias
    saida.print(f"  🏠 [titulo]{'páginas do site':<14}[/] {proprias:>4}")
    saida.print(f"  Σ  [ok]{total} páginas[/]")


@pr_app.command("metadata")
def pr_metadata_command(
    repo: Annotated[str | None, typer.Option("--repo", help="`dono/repo` (padrão: `REPOSITORIO`).")] = None,
    numero: Annotated[
        int | None, typer.Option("--number", "-n", help="Número do PR (padrão: `PR_NUMERO`).")
    ] = None,
    dry_run: Annotated[bool, typer.Option("--dry-run", help="Só lê; não escreve rótulo nem marco.")] = False,
) -> None:
    """Rotula área e tamanho do PR e herda o marco da issue que ele fecha."""
    alvo = repo or os.environ.get("REPOSITORIO", "")
    pull = numero or int(os.environ.get("PR_NUMERO") or 0)
    token = os.environ.get("GITHUB_TOKEN", "")
    if not (alvo and pull and token):
        erros.print("❌  [falha]informe `--repo` e `--number`, ou REPOSITORIO, PR_NUMERO e GITHUB_TOKEN[/]")
        raise typer.Exit(2)
    try:
        plano = pr_metadata.executar(alvo, pull, token, dry_run=dry_run)
    except RuntimeError as erro:
        erros.print(f"❌  [falha]{escape(str(erro))}[/]")
        raise typer.Exit(1) from erro
    saida.print(escape(plano.resumo(pull)))


@issue_app.command("status")
def issue_status_command(
    evento: Annotated[
        Path | None,
        typer.Option("--event", help="Payload do evento (padrão: `GITHUB_EVENT_PATH`)."),
    ] = None,
    nome: Annotated[
        str | None, typer.Option("--event-name", help="Evento (padrão: `GITHUB_EVENT_NAME`).")
    ] = None,
    dry_run: Annotated[
        bool, typer.Option("--dry-run", help="Mostra a transição sem escrever label nem Status.")
    ] = False,
) -> None:
    """Aplica a sequência de estado da issue e espelha o `Status` do Project."""
    caminho = evento or os.environ.get("GITHUB_EVENT_PATH")
    repo = os.environ.get("GITHUB_REPOSITORY", "")
    token = os.environ.get("GITHUB_TOKEN", "")
    qual = nome or os.environ.get("GITHUB_EVENT_NAME", "")
    if not (caminho and repo and token and qual):
        erros.print(
            "❌  [falha]GITHUB_REPOSITORY, GITHUB_TOKEN, GITHUB_EVENT_NAME e "
            "GITHUB_EVENT_PATH são obrigatórios[/]"
        )
        raise typer.Exit(2)
    ambiente = issue_status.Ambiente(
        evento=qual,
        repo=repo,
        token=token,
        project_token=os.environ.get("PROJECT_TOKEN") or None,
        project_owner=os.environ.get("PROJECT_OWNER") or None,
        project_number=int(os.environ.get("PROJECT_NUMBER") or 10),
        dry_run=dry_run,
    )
    try:
        issue_status.executar(ambiente, issue_status.carregar_evento(caminho))
    except RuntimeError as erro:
        erros.print(f"❌  [falha]{escape(str(erro))}[/]")
        raise typer.Exit(1) from erro


@labels_app.command("drift")
def labels_drift_command(
    repo: Annotated[str | None, typer.Option("--repo", help="`dono/repo` (padrão: `REPOSITORIO`).")] = None,
    json_saida: Json = False,
) -> None:
    """Compara o catálogo de `AREAS` com as labels do GitHub, sem escrever nada."""
    alvo = repo or os.environ.get("REPOSITORIO", "")
    token = os.environ.get("GITHUB_TOKEN", "")
    if not (alvo and token):
        erros.print("❌  [falha]informe `--repo`, ou REPOSITORIO e GITHUB_TOKEN[/]")
        raise typer.Exit(2)
    try:
        relatorio = labels_drift.executar(alvo, token)
    except GitHubErro as erro:
        erros.print(f"❌  [falha]{escape(str(erro))}[/]")
        raise typer.Exit(1) from erro
    if json_saida:
        print(json.dumps(relatorio.como_dicionario(), ensure_ascii=False, indent=2))
    else:
        icone = "✅" if relatorio.ok else "❌"
        cor = "ok" if relatorio.ok else "falha"
        estado = "PASS" if relatorio.ok else "FAIL"
        saida.print(
            f"{icone}  labels: [{cor}]{estado}[/] [fraco](só leitura)[/] {escape(relatorio.resumo())}"
        )
        for divergencia in relatorio.divergencias:
            # Escapado: o tipo vem entre colchetes e a descrição é texto do repositório, não marcação.
            saida.print(f"   - {escape(divergencia.linha())}")
    raise typer.Exit(0 if relatorio.ok else 1)


def main() -> None:
    """Entrada compatível com `python -m wyd_ops.cli`."""
    app()


if __name__ == "__main__":
    main()
