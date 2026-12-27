import json
from pathlib import Path

import pytest
from typer.testing import CliRunner

from wyd_automacao.cli.app import app

runner = CliRunner()


def test_login_simular_suite_json_gera_relatorio_e_resultados(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("WYD_EVIDENCIAS_ROOT", str(tmp_path))
    resultado = runner.invoke(app, ["login", "simular-suite", "--conjunto", "ui", "--json"])
    assert resultado.exit_code == 0
    dados = json.loads(resultado.output.strip().splitlines()[-1])
    assert dados["ok"] is True
    assert dados["sintetico"] is True
    assert dados["conjunto"] == "ui"
    assert dados["total"] == 19
    assert dados["passou"] == 16
    assert dados["limite"] == 2
    assert dados["nao_executado"] == 1
    relatorio = Path(dados["relatorio"])
    evidencias = Path(dados["evidencias"])
    assert relatorio.is_file()
    assert (evidencias / "resultados.json").is_file()
    assert evidencias.parent == tmp_path
    assert evidencias.name.startswith("testes-login-sim-")


def test_login_testar_simulado_usa_dubles(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv("WYD_EVIDENCIAS_ROOT", str(tmp_path))
    resultado = runner.invoke(app, ["login", "testar", "--simulado", "--conjunto", "ui", "--json"])
    assert resultado.exit_code == 0
    dados = json.loads(resultado.output.strip().splitlines()[-1])
    assert dados["ok"] is True
    assert dados["sintetico"] is True
    assert dados["total"] == 19


def test_login_testar_real_exige_windows(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr("os.name", "posix")
    resultado = runner.invoke(app, ["login", "testar", "--conjunto", "ui"])
    assert resultado.exit_code == 1
    assert "exige Windows" in resultado.output


def test_login_testar_humano_e_troca_pin(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv("WYD_EVIDENCIAS_ROOT", str(tmp_path))
    resultado = runner.invoke(app, ["login", "simular-suite", "--conjunto", "pin", "--troca-pin"])
    assert resultado.exit_code == 0
    assert "[PASS] PIN-09" in resultado.output
    assert "[PASS] PIN-10" in resultado.output
    assert "RESUMO total=23 PASS=23 FALHA=0 LIMITE=0 BLOQUEADO=0 NAO_EXECUTADO=0" in (
        resultado.output
    )
    assert "RELATORIO " in resultado.output
    assert "EVIDENCIAS " in resultado.output


def test_login_testar_recusa_opcoes_invalidas(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("WYD_EVIDENCIAS_ROOT", str(tmp_path))
    assert runner.invoke(app, ["login", "testar", "--conjunto", "outro"]).exit_code == 2
    assert (
        runner.invoke(
            app, ["login", "testar", "--simulado", "--conjunto", "ui", "--troca-pin"]
        ).exit_code
        == 2
    )


def test_login_simular_demora_humano_json_e_falha(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("WYD_EVIDENCIAS_ROOT", str(tmp_path))
    humano = runner.invoke(app, ["login", "simular-demora"])
    assert humano.exit_code == 0
    assert "CENARIO atraso ms=3000 status=PASS" in humano.output
    assert "CENARIO controle ms=300 status=PASS" in humano.output
    assert "RELATORIO " in humano.output
    assert "EVIDENCIAS " in humano.output

    json_saida = runner.invoke(app, ["login", "simular-demora", "--json"])
    assert json_saida.exit_code == 0
    dados = json.loads(json_saida.output.strip().splitlines()[-1])
    assert dados["ok"] is True
    assert dados["sintetico"] is True
    assert [item["nome"] for item in dados["cenarios"]] == ["atraso", "controle"]
    assert [item["status"] for item in dados["cenarios"]] == ["PASS", "PASS"]
    assert Path(dados["relatorio"]).is_file()

    falha = runner.invoke(app, ["login", "simular-demora", "--atraso-ms", "100"])
    assert falha.exit_code == 1
    assert "CENARIO atraso ms=100 status=FALHA" in falha.output
    assert runner.invoke(app, ["login", "simular-demora", "--atraso-ms", "-1"]).exit_code == 2


def test_login_ajuda_lista_comandos() -> None:
    ajuda = runner.invoke(app, ["login", "--help"])
    assert ajuda.exit_code == 0
    assert "testar" in ajuda.output
    assert "simular-suite" in ajuda.output
    assert "simular-demora" in ajuda.output
    assert "fluxo" in ajuda.output


def test_login_fluxo_ajuda_e_validacoes(tmp_path: Path) -> None:
    ajuda = runner.invoke(app, ["login", "fluxo", "--help"])
    assert ajuda.exit_code == 0
    assert "--ate" in ajuda.output
    assert "--sessao" in ajuda.output
    assert "--scenario" in ajuda.output
    assert "--sem-salvar-evidencias" in ajuda.output
    assert "--log-servidor" in ajuda.output
    assert runner.invoke(app, ["login", "fluxo", "--ate", "outro"]).exit_code == 2
    assert runner.invoke(app, ["login", "fluxo", "--ate", "pin", "--sessao", "../x"]).exit_code == 2
    assert (
        runner.invoke(app, ["login", "fluxo", "--ate", "pin", "--scenario", "a/b"]).exit_code == 2
    )


def test_login_fluxo_exige_windows(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr("os.name", "posix")
    evidencias = tmp_path / "ev"
    resultado = runner.invoke(
        app,
        ["login", "fluxo", "--ate", "pin", "--evidencias-dir", str(evidencias)],
    )
    assert resultado.exit_code == 1
    assert "exige Windows" in resultado.output
    assert not evidencias.exists()
