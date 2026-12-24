from pathlib import Path, PureWindowsPath
from types import SimpleNamespace

import pytest

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.adaptadores.relay_sistema import (
    SCRIPT_CONSULTAR_RELAY,
    SCRIPT_PARAR_RELAY,
    ControleRelaySistema,
    _executar_wsl,
    _interpretar_consulta,
    caminho_wsl,
)
from wyd_automacao.adaptadores.relogio import RelogioSistema
from wyd_automacao.dominio.recuperacao import PidfileRelay


class RelogioFalso:
    def dormir(self, segundos: float) -> None:
        _ = segundos

    def agora_utc(self) -> str:
        return "2026-12-24T12:00:00.000Z"


class ProcessosFalsos:
    def __init__(self) -> None:
        self.vivos: set[int] = set()
        self.args: dict[int, str | None] = {}
        self.encerrados: list[int] = []

    def vivo(self, pid: int) -> bool:
        return pid in self.vivos

    def nome(self, pid: int) -> str | None:
        _ = pid
        return None

    def argumentos(self, pid: int) -> str | None:
        return self.args.get(pid)

    def pids_por_nome(self, nome: str) -> tuple[int, ...]:
        _ = nome
        return ()

    def encerrar(self, pid: int) -> None:
        self.encerrados.append(pid)
        self.vivos.discard(pid)

    def encerrar_por_nome(self, nome: str) -> None:
        _ = nome


def test_caminho_wsl_converte_posix_e_windows() -> None:
    relativo = "tmp/relay.pid"
    esperado = "/" + relativo
    assert caminho_wsl(Path(relativo)) == esperado
    assert caminho_wsl(PureWindowsPath("C:\\WYD\\relay.pid")) == "/mnt/c/WYD/relay.pid"
    assert caminho_wsl(PureWindowsPath("\\tmp\\relay.pid")) == esperado


def test_interpretar_consulta_wsl() -> None:
    caminho = "/relay.pid"
    assert _interpretar_consulta("1 123 1\n", caminho) == PidfileRelay(caminho, True, 123, True)
    assert _interpretar_consulta("1 abc 0\n", caminho) == PidfileRelay(caminho, True, None, False)
    assert _interpretar_consulta(None, caminho) == PidfileRelay(caminho, False, None, False)
    assert _interpretar_consulta("\n", caminho) == PidfileRelay(caminho, False, None, False)
    assert _interpretar_consulta("invalido\n", caminho) == PidfileRelay(caminho, False, None, False)


def test_controle_relay_local_consulta_e_para(tmp_path: Path) -> None:
    processos = ProcessosFalsos()
    processos.vivos.add(99)
    processos.args[99] = "python -m wyd_automacao relay servir"
    pidfile = tmp_path / "relay.pid"
    pidfile.write_text("99\n", encoding="utf-8")
    controle = ControleRelaySistema(
        arquivos=ArquivosSistema(),
        processos=processos,
        relogio=RelogioFalso(),
        usar_wsl=False,
    )
    assert controle.consultar_pidfile(pidfile) == PidfileRelay(str(pidfile), True, 99, True)
    assert controle.parar(pidfile)
    assert processos.encerrados == [99]
    assert not pidfile.exists()


def test_controle_relay_wsl_consulta_e_para(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    chamadas: list[tuple[str, Path]] = []

    def executar_falso(script: str, pidfile: Path, timeout: float = 15.0) -> str | None:
        _ = timeout
        chamadas.append((script, pidfile))
        return "1 321 1\n" if script == SCRIPT_CONSULTAR_RELAY else "ok\n"

    monkeypatch.setattr("wyd_automacao.adaptadores.relay_sistema._executar_wsl", executar_falso)
    pidfile = tmp_path / "relay.pid"
    controle = ControleRelaySistema(
        arquivos=ArquivosSistema(),
        processos=ProcessosFalsos(),
        relogio=RelogioFalso(),
        usar_wsl=True,
    )
    assert controle.consultar_pidfile(pidfile) == PidfileRelay(str(pidfile), True, 321, True)
    assert controle.parar(pidfile)
    assert chamadas == [(SCRIPT_CONSULTAR_RELAY, pidfile), (SCRIPT_PARAR_RELAY, pidfile)]


def test_executar_wsl_monta_comando_e_trata_falhas(monkeypatch: pytest.MonkeyPatch) -> None:
    capturado: dict[str, object] = {}

    def executar_falso(comando: list[str], **kwargs: object) -> SimpleNamespace:
        capturado["comando"] = comando
        capturado["kwargs"] = kwargs
        return SimpleNamespace(returncode=0, stdout="ok\n")

    monkeypatch.setattr("subprocess.run", executar_falso)
    assert _executar_wsl("script", PureWindowsPath("C:\\WYD\\relay.pid")) == "ok\n"
    assert capturado["comando"] == [
        "wsl.exe",
        "-e",
        "sh",
        "-c",
        "script",
        "sh",
        "/mnt/c/WYD/relay.pid",
    ]

    def retornar_erro(comando: list[str], **kwargs: object) -> SimpleNamespace:
        _ = (comando, kwargs)
        return SimpleNamespace(returncode=1, stdout="")

    monkeypatch.setattr("subprocess.run", retornar_erro)
    assert _executar_wsl("script", Path("tmp/relay.pid")) is None

    def falhar(comando: list[str], **kwargs: object) -> SimpleNamespace:
        _ = (comando, kwargs)
        raise OSError("wsl ausente")

    monkeypatch.setattr("subprocess.run", falhar)
    assert _executar_wsl("script", Path("tmp/relay.pid")) is None


def test_controle_relay_wsl_falha_ao_parar(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    resposta = {"valor": "falhou\n"}

    def executar_falso(script: str, pidfile: Path, timeout: float = 15.0) -> str | None:
        _ = (script, pidfile, timeout)
        return resposta["valor"]

    monkeypatch.setattr(
        "wyd_automacao.adaptadores.relay_sistema._executar_wsl",
        executar_falso,
    )
    controle = ControleRelaySistema(
        arquivos=ArquivosSistema(),
        processos=ProcessosFalsos(),
        relogio=RelogioSistema(),
        usar_wsl=True,
    )
    assert not controle.parar(tmp_path / "relay.pid")
    resposta["valor"] = None
    assert not controle.parar(tmp_path / "relay.pid")
