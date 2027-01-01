"""CLI Typer da automacao do cliente WYD 7662."""

from __future__ import annotations

import json
from typing import Annotated

import typer
from rich import print as rich_print

from wyd_automacao import __version__
from wyd_automacao.cli.captura import app as captura_app
from wyd_automacao.cli.gm import app as gm_app
from wyd_automacao.cli.guarda import app as guarda_app
from wyd_automacao.cli.launcher import app as launcher_app
from wyd_automacao.cli.login import app as login_app
from wyd_automacao.cli.relay import app as relay_app
from wyd_automacao.cli.restart import app as restart_app
from wyd_automacao.cli.sombra import app as sombra_app
from wyd_automacao.cli.visibilidade import app as visibilidade_app
from wyd_automacao.observabilidade import configurar_logs

app = typer.Typer(
    name="wyd-automacao",
    help="Automacao operacional do cliente WYD 7662.",
    no_args_is_help=True,
)
app.add_typer(captura_app, name="captura")
app.add_typer(gm_app, name="gm")
app.add_typer(guarda_app, name="guarda")
app.add_typer(launcher_app, name="launcher")
app.add_typer(relay_app, name="relay")
app.add_typer(login_app, name="login")
app.add_typer(restart_app, name="restart")
app.add_typer(sombra_app, name="sombra")
app.add_typer(visibilidade_app, name="visibilidade")


@app.callback()
def raiz() -> None:
    """Agrupa os comandos da automacao."""


@app.command("diagnostico")
def diagnostico(
    json_saida: Annotated[bool, typer.Option("--json", help="Saida legivel por maquina")] = False,
) -> None:
    """Mostra a versao e os comandos da automacao."""
    configurar_logs(json_saida=json_saida)
    dados = {"ferramenta": "wyd-automacao", "versao": __version__}
    if json_saida:
        typer.echo(json.dumps(dados, ensure_ascii=True, sort_keys=True))
    else:
        rich_print(f"wyd-automacao {__version__}")
        rich_print(
            "Automacao completa em Python: launcher validar, login fluxo, login testar,"
            " restart validar, visibilidade validar, relay, captura, guarda e sombra."
        )


def main() -> None:
    """Ponto de entrada do console script."""
    app()
