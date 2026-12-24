import subprocess
import sys
import time
from pathlib import Path

import pytest

from wyd_automacao.adaptadores.trava import TravaArquivo, TravaOcupadaError

CODIGO_HOLDER = (
    "import sys, time\n"
    "from pathlib import Path\n"
    "from wyd_automacao.adaptadores.trava import TravaArquivo\n"
    "trava = TravaArquivo(Path(sys.argv[1]), 'holder')\n"
    "trava.adquirir()\n"
    "Path(sys.argv[2]).write_text('pronto')\n"
    "time.sleep(30)\n"
)


def test_trava_bloqueia_outro_processo_e_libera_ao_terminar(tmp_path: Path) -> None:
    lock = tmp_path / "execucao.lock"
    pronto = tmp_path / "pronto.txt"
    holder = subprocess.Popen(  # noqa: S603
        [sys.executable, "-c", CODIGO_HOLDER, str(lock), str(pronto)]
    )
    try:
        limite = time.monotonic() + 5
        while not pronto.exists() and time.monotonic() < limite:
            assert holder.poll() is None, f"holder saiu com {holder.returncode}"
            time.sleep(0.02)
        assert pronto.exists()
        concorrente = TravaArquivo(lock, '{"pid": 2}\n')
        with pytest.raises(TravaOcupadaError):
            concorrente.adquirir()
        assert lock.read_text(encoding="utf-8") == "holder"
    finally:
        holder.terminate()
        holder.wait(timeout=5)
    with TravaArquivo(lock, '{"pid": 3}\n') as trava:
        assert trava.caminho == lock
        assert "3" in lock.read_text(encoding="utf-8")
