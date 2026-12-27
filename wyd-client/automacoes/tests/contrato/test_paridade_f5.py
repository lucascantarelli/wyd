import json
from pathlib import Path

from wyd_automacao.dominio.coordenadas import (
    C_AREA_SENHA_ALTURA,
    C_AREA_SENHA_LARGURA,
    C_AREA_SENHA_X,
    C_AREA_SENHA_Y,
    C_CAMPO_ID,
    C_CAMPO_SENHA,
    C_CANAL_1,
    C_CONECTAR_SELECAO,
    C_GRUPO_WYD,
    C_LAUNCHER_JOGAR,
    C_LOGIN,
    C_PIN_CONFIRMAR,
    C_PIN_LIMITE_Y,
    C_PIN_TECLADO_ALTURA,
    C_PIN_TECLADO_LARGURA,
    C_PIN_TECLADO_X,
    C_PIN_TECLADO_Y,
)
from wyd_automacao.dominio.ocr import REGIOES_OCR
from wyd_automacao.dominio.pin_tela import GLIFOS_PIN

FIXTURES = Path(__file__).resolve().parents[1] / "fixtures"
LEGADO = json.loads((FIXTURES / "legado-paridade-f5.json").read_text(encoding="utf-8"))


def _regiao(valor: list[object]) -> tuple[int, int, int, int, tuple[int, ...]]:
    x, y, largura, altura, escalas = valor
    assert isinstance(x, int) and isinstance(y, int)
    assert isinstance(largura, int) and isinstance(altura, int)
    assert isinstance(escalas, list)
    return (x, y, largura, altura, tuple(int(item) for item in escalas))


def test_glifos_pin_python_conferem_com_legado() -> None:
    legado = dict(LEGADO["glifos_pin"])
    assert len(legado) == 10
    assert legado == dict(GLIFOS_PIN)


def test_regioes_ocr_python_conferem_com_legado() -> None:
    for nome_python, valor in LEGADO["regioes_comum"].items():
        regiao = REGIOES_OCR[nome_python]
        assert (regiao.x, regiao.y, regiao.largura, regiao.altura, regiao.escalas) == _regiao(valor)
    for nome_python, valor in LEGADO["regioes_login"].items():
        regiao = REGIOES_OCR[nome_python]
        assert (regiao.x, regiao.y, regiao.largura, regiao.altura, regiao.escalas) == _regiao(valor)


def test_coordenadas_do_launcher_e_selecao_conferem_com_legado() -> None:
    assert tuple(LEGADO["launcher_jogar"]) == C_LAUNCHER_JOGAR
    cliques = [tuple(item) for item in LEGADO["selecao_cliques"]]
    assert cliques == [C_GRUPO_WYD, C_CANAL_1, C_CONECTAR_SELECAO]


def test_coordenadas_e_areas_do_login_e_pin_conferem_com_legado() -> None:
    assert [tuple(item) for item in LEGADO["login_campos"]] == [C_CAMPO_ID, C_CAMPO_SENHA]
    assert tuple(LEGADO["login_clique"]) == C_LOGIN
    assert tuple(LEGADO["area_senha"]) == (
        C_AREA_SENHA_X,
        C_AREA_SENHA_Y,
        C_AREA_SENHA_LARGURA,
        C_AREA_SENHA_ALTURA,
    )
    assert tuple(LEGADO["pin_teclado_tamanho"]) == (
        C_PIN_TECLADO_LARGURA,
        C_PIN_TECLADO_ALTURA,
    )
    assert tuple(LEGADO["pin_origem"]) == (C_PIN_TECLADO_X, C_PIN_TECLADO_Y)
    assert int(LEGADO["pin_limite_y"]) == C_PIN_LIMITE_Y
    assert tuple(LEGADO["pin_confirmar_fluxo"]) == C_PIN_CONFIRMAR
