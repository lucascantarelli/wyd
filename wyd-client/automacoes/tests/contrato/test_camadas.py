from pathlib import Path

RAIZ = Path(__file__).resolve().parents[2] / "src" / "wyd_automacao"


def test_dominio_nao_importa_adaptadores_windows() -> None:
    proibidos = (
        "pywin32",
        "win32",
        "mss",
        "PIL",
        "typer",
        "structlog",
        "subprocess",
        "pathlib",
    )
    for arquivo in (RAIZ / "dominio").rglob("*.py"):
        texto = arquivo.read_text(encoding="utf-8")
        for proibido in proibidos:
            assert proibido not in texto, f"{arquivo.relative_to(RAIZ)} importa {proibido}"


def test_aplicacao_nao_importa_adaptadores_nem_cli() -> None:
    proibidos = (
        "wyd_automacao.adaptadores",
        "wyd_automacao.cli",
        "typer",
        "subprocess",
        "structlog",
        "http.server",
        "socket",
    )
    for arquivo in (RAIZ / "aplicacao").rglob("*.py"):
        texto = arquivo.read_text(encoding="utf-8")
        for proibido in proibidos:
            assert proibido not in texto, f"{arquivo.relative_to(RAIZ)} importa {proibido}"


def test_portas_nao_importam_adaptadores() -> None:
    for arquivo in (RAIZ / "portas").rglob("*.py"):
        texto = arquivo.read_text(encoding="utf-8")
        assert "wyd_automacao.adaptadores" not in texto
        assert "subprocess" not in texto


def test_camadas_puras_existem() -> None:
    assert (RAIZ / "dominio").is_dir()
    assert (RAIZ / "aplicacao").is_dir()
    assert (RAIZ / "portas").is_dir()
    assert (RAIZ / "observabilidade.py").is_file()
