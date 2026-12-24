from pathlib import Path

RAIZ = Path(__file__).resolve().parents[2] / "src" / "wyd_automacao"
CAMADAS_PURAS = {"dominio", "observabilidade.py"}


def test_dominio_nao_importa_adaptadores_windows() -> None:
    for arquivo in (RAIZ / "dominio").rglob("*.py"):
        texto = arquivo.read_text(encoding="utf-8")
        for proibido in ("pywin32", "win32", "mss", "PIL", "typer", "structlog", "subprocess"):
            assert proibido not in texto, f"{arquivo.relative_to(RAIZ)} importa {proibido}"


def test_camadas_puras_existem() -> None:
    assert (RAIZ / "dominio").is_dir()
    assert (RAIZ / "observabilidade.py").is_file()
    assert CAMADAS_PURAS
