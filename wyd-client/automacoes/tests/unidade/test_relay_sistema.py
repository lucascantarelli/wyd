from pathlib import Path

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.adaptadores.relay_sistema import ControleRelaySistema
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
    )
    assert controle.consultar_pidfile(pidfile) == PidfileRelay(str(pidfile), True, 99, True)
    assert controle.parar(pidfile)
    assert processos.encerrados == [99]
    assert not pidfile.exists()


def test_controle_relay_windows_aceita_python_pelo_nome(tmp_path: Path) -> None:
    processos = ProcessosFalsos()
    processos.vivos.add(77)
    processos.nome = lambda _pid: "python"  # type: ignore[method-assign]
    pidfile = tmp_path / "relay.pid"
    pidfile.write_text("77\n", encoding="utf-8")
    controle = ControleRelaySistema(
        arquivos=ArquivosSistema(),
        processos=processos,
        relogio=RelogioFalso(),
    )
    assert controle.consultar_pidfile(pidfile).vivo is True
    assert controle.parar(pidfile)
    assert processos.encerrados == [77]
