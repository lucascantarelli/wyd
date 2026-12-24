"""CLI Typer da automacao do cliente WYD 7662."""

from __future__ import annotations

import json
from typing import Annotated

import typer
from rich import print as rich_print

from wyd_automacao import __version__
from wyd_automacao.cli.captura import app as captura_app
from wyd_automacao.cli.login import app as login_app
from wyd_automacao.cli.relay import app as relay_app
from wyd_automacao.cli.sombra import app as sombra_app
from wyd_automacao.observabilidade import configurar_logs

app = typer.Typer(
    name="wyd-automacao",
    help="Automacao operacional do cliente WYD 7662.",
    no_args_is_help=True,
)
app.add_typer(captura_app, name="captura")
app.add_typer(relay_app, name="relay")
app.add_typer(login_app, name="login")
app.add_typer(sombra_app, name="sombra")


@app.callback()
def raiz() -> None:
    """Agrupa os comandos da automacao."""


@app.command("diagnostico")
def diagnostico(
    json_saida: Annotated[bool, typer.Option("--json", help="Saida legivel por maquina")] = False,
) -> None:
    """Mostra a versao e o estado da fase atual da automacao."""
    configurar_logs(json_saida=json_saida)
    dados = {"ferramenta": "wyd-automacao", "versao": __version__}
    if json_saida:
        typer.echo(json.dumps(dados, ensure_ascii=True, sort_keys=True))
    else:
        rich_print(f"wyd-automacao {__version__}")
        rich_print(
            "Fase F6 implementada; fluxo de login cortado para Python e sombra disponivel;"
            " demais fluxos seguem em client/ ate o corte final."
        )


def main() -> None:
    """Ponto de entrada do console script."""
    app()
