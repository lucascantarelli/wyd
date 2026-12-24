import subprocess
import sys
import time

from wyd_automacao.adaptadores.processo import ProcessosSistema


def _esperar(condicao: object, timeout: float = 3.0) -> bool:
    limite = time.monotonic() + timeout
    while time.monotonic() < limite:
        if condicao():  # type: ignore[operator]
            return True
        time.sleep(0.02)
    return bool(condicao())  # type: ignore[operator]


def test_consulta_e_encerra_processo_real() -> None:
    processos = ProcessosSistema()
    filho = subprocess.Popen(
        [sys.executable, "-c", "import time; time.sleep(30)"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    try:
        assert _esperar(lambda: processos.vivo(filho.pid))
        nome = processos.nome(filho.pid)
        assert nome
        assert "time.sleep" in (processos.argumentos(filho.pid) or "")
        assert filho.pid in processos.pids_por_nome(nome)
        processos.encerrar(filho.pid)
        assert _esperar(lambda: not processos.vivo(filho.pid))
        filho.wait(timeout=5)
    finally:
        if filho.poll() is None:
            filho.kill()
            filho.wait(timeout=5)


def test_consultas_com_pid_invalido() -> None:
    processos = ProcessosSistema()
    assert not processos.vivo(0)
    assert not processos.vivo(-1)
    assert not processos.vivo(999999999)
    assert processos.nome(0) is None
    assert processos.nome(999999999) is None
    assert processos.argumentos(0) is None
    assert processos.argumentos(999999999) is None
    assert processos.pids_por_nome("nao-existe-xyz") == ()
    processos.encerrar(0)
    processos.encerrar(-1)
    processos.encerrar(999999999)
