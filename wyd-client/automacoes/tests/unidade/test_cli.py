import json

import pytest
from typer.testing import CliRunner

from wyd_automacao import __version__
from wyd_automacao.cli.app import app

runner = CliRunner()


def test_diagnostico_humano() -> None:
    resultado = runner.invoke(app, ["diagnostico"])
    assert resultado.exit_code == 0
    assert __version__ in resultado.output
    assert "Automacao completa em Python" in resultado.output


def test_diagnostico_json() -> None:
    resultado = runner.invoke(app, ["diagnostico", "--json"])
    assert resultado.exit_code == 0
    dados = json.loads(resultado.output.strip().splitlines()[-1])
    assert dados == {"ferramenta": "wyd-automacao", "versao": __version__}


def test_sem_argumentos_mostra_ajuda() -> None:
    resultado = runner.invoke(app, [])
    assert "diagnostico" in resultado.output
    assert "captura" in resultado.output
    assert "gm" in resultado.output
    assert "launcher" in resultado.output
    assert "relay" in resultado.output
    assert "login" in resultado.output
    assert "sombra" in resultado.output


def test_ajuda_dos_subcomandos() -> None:
    captura = runner.invoke(app, ["captura", "--help"])
    assert captura.exit_code == 0
    assert "status" in captura.output
    assert "recuperar" in captura.output
    relay = runner.invoke(app, ["relay", "--help"])
    assert relay.exit_code == 0
    assert "servir" in relay.output
    assert "status" in relay.output
    login = runner.invoke(app, ["login", "--help"])
    assert login.exit_code == 0
    assert "testar" in login.output
    assert "fluxo" in login.output
    sombra = runner.invoke(app, ["sombra", "--help"])
    assert sombra.exit_code == 0
    assert "observar" in sombra.output
    observar = runner.invoke(app, ["sombra", "observar", "--help"])
    assert observar.exit_code == 0
    assert "--intervalo-s" in observar.output
    assert "--parada" in observar.output
    assert "--max-pngs" in observar.output
    gm = runner.invoke(app, ["gm", "--help"])
    assert gm.exit_code == 0
    assert "dois-clientes" in gm.output
    gm_dois = runner.invoke(app, ["gm", "dois-clientes", "--help"])
    assert gm_dois.exit_code == 0
    assert "--alvo-b" in gm_dois.output
    assert "--log-servidor" in gm_dois.output


def test_sombra_observar_exige_windows(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr("os.name", "posix")
    resultado = runner.invoke(app, ["sombra", "observar"])
    assert resultado.exit_code == 1
    assert "exige Windows" in resultado.output
