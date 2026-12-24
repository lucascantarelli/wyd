import json
from pathlib import Path

import pytest
from typer.testing import CliRunner

from wyd_automacao.adaptadores.trava import TravaArquivo
from wyd_automacao.cli import relay as relay_cli
from wyd_automacao.cli.app import app

runner = CliRunner()


def test_captura_status_json_vazio(tmp_path: Path) -> None:
    resultado = runner.invoke(
        app,
        [
            "captura",
            "status",
            "--logs-dir",
            str(tmp_path),
            "--pidfile",
            str(tmp_path / "relay.pid"),
            "--json",
        ],
    )
    assert resultado.exit_code == 0
    dados = json.loads(resultado.output.strip().splitlines()[-1])
    assert dados["logs_dir"] == str(tmp_path)
    assert [item["fluxo"] for item in dados["fluxos"]] == ["restart", "visibilidade"]
    assert all(not item["presente"] for item in dados["fluxos"])
    assert dados["relay"]["presente"] is False


def test_captura_status_humano_e_ilegivel(tmp_path: Path) -> None:
    (tmp_path / "restart-ativa.json").write_text("{ruim", encoding="utf-8")
    resultado = runner.invoke(
        app,
        [
            "captura",
            "status",
            "--logs-dir",
            str(tmp_path),
            "--pidfile",
            str(tmp_path / "relay.pid"),
        ],
    )
    assert resultado.exit_code == 0
    assert "CAPTURA fluxo=restart estado=ilegivel" in resultado.output
    assert "CAPTURA fluxo=visibilidade estado=ausente" in resultado.output
    assert "CAPTURA relay pidfile=" in resultado.output


def test_captura_recuperar_ausente_e_json(tmp_path: Path) -> None:
    logs = tmp_path / "logs"
    resultado = runner.invoke(
        app,
        [
            "captura",
            "recuperar",
            "--fluxo",
            "restart",
            "--logs-dir",
            str(logs),
            "--pidfile",
            str(tmp_path / "relay.pid"),
            "--json",
        ],
    )
    assert resultado.exit_code == 0
    dados = json.loads(resultado.output.strip().splitlines()[-1])
    assert dados["ok"] is True
    assert dados["fluxos"][0]["estado"] == "ausente"
    assert (logs / "execucao.lock").exists()


def test_captura_recuperar_estado_ilegivel(tmp_path: Path) -> None:
    arquivo = tmp_path / "estado.json"
    arquivo.write_text('{"status": "ativa"}', encoding="utf-8")
    resultado = runner.invoke(
        app,
        [
            "captura",
            "recuperar",
            "--fluxo",
            "restart",
            "--estado-arquivo",
            str(arquivo),
            "--logs-dir",
            str(tmp_path),
            "--pidfile",
            str(tmp_path / "relay.pid"),
        ],
    )
    assert resultado.exit_code == 1
    assert "RECUPERACAO_RESTART estado=ilegivel" in resultado.output


def test_captura_recuperar_recusa_fluxo_e_estado_arquivo(tmp_path: Path) -> None:
    assert runner.invoke(app, ["captura", "recuperar", "--fluxo", "outro"]).exit_code == 2
    assert (
        runner.invoke(
            app,
            [
                "captura",
                "recuperar",
                "--estado-arquivo",
                str(tmp_path / "estado.json"),
            ],
        ).exit_code
        == 2
    )


def test_captura_recuperar_bloqueado_pela_trava(tmp_path: Path) -> None:
    logs = tmp_path / "logs"
    with TravaArquivo(logs / "execucao.lock"):
        resultado = runner.invoke(
            app,
            [
                "captura",
                "recuperar",
                "--fluxo",
                "restart",
                "--logs-dir",
                str(logs),
                "--pidfile",
                str(tmp_path / "relay.pid"),
            ],
        )
        json_bloqueado = runner.invoke(
            app,
            [
                "captura",
                "recuperar",
                "--fluxo",
                "restart",
                "--logs-dir",
                str(logs),
                "--pidfile",
                str(tmp_path / "relay.pid"),
                "--json",
            ],
        )
    assert resultado.exit_code == 3
    assert "RECUPERACAO bloqueado=execucao_em_andamento" in resultado.output
    assert json_bloqueado.exit_code == 3
    assert json.loads(json_bloqueado.output.strip().splitlines()[-1]) == {
        "ok": False,
        "bloqueado": "execucao_em_andamento",
    }
    json_resultado = runner.invoke(
        app,
        [
            "captura",
            "recuperar",
            "--fluxo",
            "restart",
            "--logs-dir",
            str(logs),
            "--pidfile",
            str(tmp_path / "relay.pid"),
            "--json",
        ],
    )
    assert json_resultado.exit_code == 0


def test_relay_servir_recusa_windows(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(relay_cli, "_rodando_no_windows", lambda: True)
    pidfile = tmp_path / "relay.pid"
    resultado = runner.invoke(
        app,
        ["relay", "servir", "--pidfile", str(pidfile)],
    )
    assert resultado.exit_code == 1
    assert "relay erro=exige_wsl" in resultado.output
    assert not pidfile.exists()


def test_relay_status_sem_servidor(tmp_path: Path) -> None:
    from socket import AF_INET, SOCK_STREAM, socket

    with socket(AF_INET, SOCK_STREAM) as sock:
        sock.bind(("127.0.0.1", 0))
        porta = sock.getsockname()[1]
    resultado = runner.invoke(
        app,
        [
            "relay",
            "status",
            "--ctl-url",
            f"http://127.0.0.1:{porta}",
            "--pidfile",
            str(tmp_path / "relay.pid"),
            "--json",
        ],
    )
    assert resultado.exit_code == 1
    dados = json.loads(resultado.output.strip().splitlines()[-1])
    assert dados["ok"] is False
    assert dados["vivo"] is False
    assert dados["url"].endswith("/status")
