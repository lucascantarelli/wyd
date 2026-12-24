import json
import sys
from pathlib import Path

from wyd_automacao.adaptadores.captura import CapturaCliSistema


def _script(tmp_path: Path, corpo: str) -> Path:
    caminho = tmp_path / "captura-falsa"
    caminho.write_text(f"#!{sys.executable}\n{corpo}", encoding="utf-8")
    caminho.chmod(0o755)
    return caminho


def test_captura_cli_monta_o_comando_do_legado(tmp_path: Path) -> None:
    script = _script(
        tmp_path,
        "import json, sys\n"
        "from pathlib import Path\n"
        "raiz = Path(sys.argv[sys.argv.index('--capture-root') + 1])\n"
        "(raiz / 'chamada.json').write_text(json.dumps(sys.argv[1:]))\n",
    )
    capture_root = tmp_path / "sessoes"
    capture_root.mkdir()
    codigo = CapturaCliSistema().parar(script, capture_root, "sessao-a", 5.0)
    assert codigo == 0
    chamada = json.loads((capture_root / "chamada.json").read_text(encoding="utf-8"))
    assert chamada == [
        "stop",
        "--capture-root",
        str(capture_root),
        "--session-id",
        "sessao-a",
    ]


def test_captura_cli_retorna_codigo_de_saida() -> None:
    resultado = CapturaCliSistema().parar(
        Path("/caminho/inexistente/wyd-captura"),
        Path("."),
        "sessao-a",
        1.0,
    )
    assert resultado == 127


def test_captura_cli_timeout_e_codigo_diferente(tmp_path: Path) -> None:
    lento = _script(tmp_path, "import time\ntime.sleep(5)\n")
    assert CapturaCliSistema().parar(lento, tmp_path, "s", 0.05) == 124
    falha = _script(tmp_path, "import sys\nsys.exit(3)\n")
    assert CapturaCliSistema().parar(falha, tmp_path, "s", 5.0) == 3
