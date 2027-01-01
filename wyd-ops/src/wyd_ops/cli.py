"""CLI de operação do `wyd-ops`.

Contrato:

- `pr metadata` — rótulo de área e de tamanho do PR e marco herdado da issue que ele fecha;
- `issue status` — sequência `proposta → aceita → em-andamento → em-revisao` e espelho no Project;
- `labels drift` — confere cor, descrição e uso do catálogo de `AREAS` contra as labels do GitHub, só
  leitura.

O antigo gate de domínios e a montagem própria do site foram descontinuados e removidos em
2027-01-01. A verificação da documentação é o build estrito do Zensical (`make doc-build` e o action
`docs-check`).
"""

from __future__ import annotations

import json
import os
from pathlib import Path
from typing import Annotated

import typer
from rich.markup import escape

from . import __version__
from .console import configurar_log, erros, saida
from .github import GitHubErro
from .issue import status as issue_status
from .labels import drift as labels_drift
from .pr import metadata as pr_metadata

app = typer.Typer(
    name="wyd-ops",
    help="Operação do WYD 0.1.0: metadados de pull request, estado de issue e rótulos.",
    no_args_is_help=True,
    add_completion=False,
    rich_markup_mode="rich",
)
pr_app = typer.Typer(help="Metadados de pull request.", no_args_is_help=True)
issue_app = typer.Typer(help="Estado das issues.", no_args_is_help=True)
labels_app = typer.Typer(help="Catálogo de rótulos × GitHub.", no_args_is_help=True)
app.add_typer(pr_app, name="pr")
app.add_typer(issue_app, name="issue")
app.add_typer(labels_app, name="labels")

Json = Annotated[bool, typer.Option("--json", help="Saída JSON legível por agente.")]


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
