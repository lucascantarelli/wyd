import json

from typer.testing import CliRunner

from wyd_automacao import __version__
from wyd_automacao.cli.app import app

runner = CliRunner()


def test_diagnostico_humano() -> None:
    resultado = runner.invoke(app, ["diagnostico"])
    assert resultado.exit_code == 0
    assert __version__ in resultado.output


def test_diagnostico_json() -> None:
    resultado = runner.invoke(app, ["diagnostico", "--json"])
    assert resultado.exit_code == 0
    dados = json.loads(resultado.output.strip().splitlines()[-1])
    assert dados == {"ferramenta": "wyd-automacao", "versao": __version__}


def test_sem_argumentos_mostra_ajuda() -> None:
    resultado = runner.invoke(app, [])
    assert "diagnostico" in resultado.output
