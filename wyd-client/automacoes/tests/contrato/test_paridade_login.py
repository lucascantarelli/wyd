import json
from pathlib import Path

from wyd_automacao.dominio.casos_login import (
    CASOS_LOGIN,
    CASOS_POR_ID,
    casos_do_conjunto,
)

FIXTURES = Path(__file__).resolve().parents[1] / "fixtures"
LEGADO = json.loads((FIXTURES / "legado-paridade-login.json").read_text(encoding="utf-8"))


def test_catalogo_python_cobre_todos_os_ids_do_testes_login_ps1() -> None:
    ids_legado = set(LEGADO["ids"])
    ids_python = {caso.id for caso in CASOS_LOGIN}
    assert len(ids_legado) == 56
    assert ids_python == ids_legado


def test_catalogo_python_copia_nome_e_esperado_do_legado() -> None:
    achados: dict[str, list[str]] = LEGADO["casos"]
    assert len(achados) >= 40
    for caso_id, (nome, esperado) in achados.items():
        caso = CASOS_POR_ID[caso_id]
        assert caso.nome == nome
        assert caso.esperado == esperado


def test_catalogo_python_mantem_contagens_por_conjunto() -> None:
    assert len(casos_do_conjunto("ui")) == 19
    assert len(casos_do_conjunto("recusas")) == 8
    assert len(casos_do_conjunto("pin")) == 19
    assert len(casos_do_conjunto("pin", troca_pin=True)) == 23
    assert len(casos_do_conjunto("criacao")) == 6
    assert len(casos_do_conjunto("todos")) == 52
    assert len(casos_do_conjunto("todos", troca_pin=True)) == 56
