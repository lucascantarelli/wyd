import json
import os
import socket
import subprocess
import sys
import time
import urllib.request
from pathlib import Path

import pytest
from typer.testing import CliRunner

from wyd_automacao.adaptadores.processo import ProcessosSistema
from wyd_automacao.adaptadores.relay_sistema import SCRIPT_CONSULTAR_RELAY, SCRIPT_PARAR_RELAY
from wyd_automacao.cli.app import app

runner = CliRunner()


def _porta_livre() -> int:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as sock:
        sock.bind(("127.0.0.1", 0))
        return int(sock.getsockname()[1])


def _comando_relay(pidfile: Path, listen_port: int, peer_port: int, ctl_port: int) -> list[str]:
    return [
        sys.executable,
        "-m",
        "wyd_automacao",
        "relay",
        "servir",
        "--listen-port",
        str(listen_port),
        "--peer-port",
        str(peer_port),
        "--ctl-port",
        str(ctl_port),
        "--pidfile",
        str(pidfile),
    ]


def _rodar_script_sh(
    script: str, pidfile: Path, *, timeout: float = 10.0
) -> subprocess.CompletedProcess[str]:
    return subprocess.run(  # noqa: S603
        ["/bin/sh", "-c", script, "sh", str(pidfile)],
        capture_output=True,
        text=True,
        encoding="utf-8",
        timeout=timeout,
        check=False,
    )


def _esperar_status(
    url: str, processo: subprocess.Popen[str], timeout: float = 5.0
) -> dict[str, object]:
    limite = time.monotonic() + timeout
    while time.monotonic() < limite:
        if processo.poll() is not None:
            saida, erro = processo.communicate(timeout=1)
            raise AssertionError(
                f"relay saiu cedo rc={processo.returncode}\nstdout={saida}\nstderr={erro}"
            )
        try:
            with urllib.request.urlopen(url, timeout=0.5) as resposta:  # noqa: S310
                return dict(json.loads(resposta.read().decode("utf-8")))
        except OSError:
            time.sleep(0.05)
    raise AssertionError("relay nao respondeu /status")


def test_relay_servir_registra_pidfile_recusa_segunda_e_para_por_sigterm(
    tmp_path: Path,
) -> None:
    listen_port = _porta_livre()
    peer_port = _porta_livre()
    ctl_port = _porta_livre()
    pidfile = tmp_path / "relay.pid"
    comando = _comando_relay(pidfile, listen_port, peer_port, ctl_port)
    processo = subprocess.Popen(  # noqa: S603
        comando,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    try:
        url = f"http://127.0.0.1:{ctl_port}/status"
        assert _esperar_status(url, processo) == {"connection": False}
        assert pidfile.read_text(encoding="utf-8").strip() == str(processo.pid)

        status = runner.invoke(
            app,
            [
                "relay",
                "status",
                "--ctl-url",
                f"http://127.0.0.1:{ctl_port}",
                "--pidfile",
                str(pidfile),
                "--json",
            ],
        )
        assert status.exit_code == 0
        dados = json.loads(status.output.strip().splitlines()[-1])
        assert dados["ok"] is True
        assert dados["connection"] is False
        assert dados["vivo"] is True
        assert dados["pid"] == processo.pid

        segunda = subprocess.run(  # noqa: S603
            comando,
            capture_output=True,
            text=True,
            timeout=8,
            check=False,
        )
        assert segunda.returncode == 1
        assert "relay ja ativo" in segunda.stderr
    finally:
        if processo.poll() is None:
            processo.terminate()
        try:
            stdout, stderr = processo.communicate(timeout=5)
        except subprocess.TimeoutExpired:
            processo.kill()
            stdout, stderr = processo.communicate(timeout=5)
    assert processo.returncode == 0
    assert "relay escutando" in stdout
    assert stderr == ""
    assert not pidfile.exists()


@pytest.mark.skipif(os.name == "nt", reason="scripts sh do WSL nao existem no Windows")
def test_script_wsl_para_relay_python_real_aguardando_encerramento(tmp_path: Path) -> None:
    listen_port = _porta_livre()
    peer_port = _porta_livre()
    ctl_port = _porta_livre()
    pidfile = tmp_path / "relay.pid"
    comando = _comando_relay(pidfile, listen_port, peer_port, ctl_port)
    processo = subprocess.Popen(  # noqa: S603
        comando,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    try:
        url = f"http://127.0.0.1:{ctl_port}/status"
        _esperar_status(url, processo)
        assert pidfile.read_text(encoding="utf-8").strip() == str(processo.pid)
        parada = _rodar_script_sh(SCRIPT_PARAR_RELAY, pidfile)
        assert parada.returncode == 0
        assert parada.stdout.strip() == "ok"
        assert not pidfile.exists()
        assert processo.poll() == 0
    finally:
        if processo.poll() is None:
            processo.kill()
            processo.wait(timeout=5)


@pytest.mark.skipif(os.name == "nt", reason="scripts sh do WSL nao existem no Windows")
def test_script_wsl_para_relay_falha_mantem_pidfile(tmp_path: Path) -> None:
    pidfile = tmp_path / "relay.pid"
    codigo = (
        "import signal, time\n"
        "signal.signal(signal.SIGTERM, signal.SIG_IGN)\n"
        "print('pronto', flush=True)\n"
        "time.sleep(30)\n"
    )
    processo = subprocess.Popen(  # noqa: S603
        [sys.executable, "-u", "-c", codigo, "relay_restart.py"],
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        text=True,
    )
    try:
        assert processo.stdout is not None
        assert processo.stdout.readline().strip() == "pronto"
        pidfile.write_text(f"{processo.pid}\n", encoding="utf-8")
        parada = _rodar_script_sh(SCRIPT_PARAR_RELAY, pidfile)
        assert parada.returncode == 0
        assert parada.stdout.strip() == "falhou"
        assert pidfile.exists()
        assert processo.poll() is None
    finally:
        if processo.poll() is None:
            processo.kill()
            processo.wait(timeout=5)
        if processo.stdout is not None:
            processo.stdout.close()


@pytest.mark.skipif(os.name == "nt", reason="scripts sh do WSL nao existem no Windows")
def test_scripts_wsl_do_relay_consultam_e_param_processo_real(tmp_path: Path) -> None:
    pidfile = tmp_path / "relay.pid"
    processo = subprocess.Popen(
        [sys.executable, "-c", "import time; time.sleep(30)", "relay_restart.py"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    processos = ProcessosSistema()
    try:
        limite = time.monotonic() + 5
        while time.monotonic() < limite:
            if "relay_restart.py" in (processos.argumentos(processo.pid) or ""):
                break
            assert processo.poll() is None
            time.sleep(0.02)
        else:
            raise AssertionError("processo falso sem argumentos esperados")
        pidfile.write_text(f"{processo.pid}\n", encoding="utf-8")
        consulta = _rodar_script_sh(SCRIPT_CONSULTAR_RELAY, pidfile)
        assert consulta.returncode == 0
        assert consulta.stdout.strip() == f"1 {processo.pid} 1"
        parada = _rodar_script_sh(SCRIPT_PARAR_RELAY, pidfile)
        assert parada.returncode == 0
        assert parada.stdout.strip() == "ok"
        assert not pidfile.exists()
        assert processo.poll() is not None
    finally:
        if processo.poll() is None:
            processo.kill()
            processo.wait(timeout=5)
