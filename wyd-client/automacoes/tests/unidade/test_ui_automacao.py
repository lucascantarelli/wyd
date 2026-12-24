import pytest
from apoio_f5 import EntradaFalsa, JanelaFalsa, RelogioFalso

from wyd_automacao.aplicacao.ui import (
    clicar_cliente,
    enviar_login_cliente,
    enviar_pin_cliente,
    focar,
    limpar_campo_cliente,
)
from wyd_automacao.dominio.coordenadas import C_CAMPO_ID, C_LOGIN
from wyd_automacao.dominio.login import LayoutPin


def test_focar_e_clicar_cliente_usam_area_da_janela() -> None:
    janela = JanelaFalsa()
    entrada = EntradaFalsa()
    relogio = RelogioFalso()
    focar(janela, relogio, 10)
    clicar_cliente(janela, entrada, 10, 5, 7)
    assert janela.focos == [10]
    assert relogio.dormidas == [0.2]
    assert entrada.cliques == [(8, 33)]


def test_limpar_campo_cliente_reproduz_teclas_e_esperas() -> None:
    janela = JanelaFalsa()
    entrada = EntradaFalsa()
    relogio = RelogioFalso()
    limpar_campo_cliente(janela, entrada, relogio, 10, C_CAMPO_ID)
    assert entrada.cliques == [(430, 299)]
    assert entrada.teclas == [
        ("END", 1),
        ("BACKSPACE", 24),
        ("DELETE", 12),
    ]
    assert relogio.dormidas == [0.1, 0.05, 0.08, 0.08]


def test_enviar_login_cliente_preenche_campos_e_clica_login() -> None:
    janela = JanelaFalsa()
    entrada = EntradaFalsa()
    relogio = RelogioFalso()
    enviar_login_cliente(janela, entrada, relogio, 10, "usuario", "senha")
    assert entrada.textos == ["usuario", "senha"]
    assert entrada.cliques[-1] == (3 + C_LOGIN[0], 26 + C_LOGIN[1])
    assert len(entrada.teclas) == 6


def test_enviar_login_cliente_com_enter_nao_clica_login() -> None:
    janela = JanelaFalsa()
    entrada = EntradaFalsa()
    relogio = RelogioFalso()
    enviar_login_cliente(janela, entrada, relogio, 10, "usuario", "senha", enter=True)
    assert entrada.textos == ["usuario", "senha"]
    assert entrada.teclas[-1] == ("ENTER", 1)
    assert len(entrada.cliques) == 2


def test_enviar_pin_cliente_clica_digitos_do_mapa() -> None:
    entrada = EntradaFalsa()
    relogio = RelogioFalso()
    layout = LayoutPin(
        "12345",
        "67890",
        mapa=(
            ("1", (10, 20)),
            ("2", (30, 20)),
            ("3", (50, 20)),
            ("4", (70, 20)),
            ("5", (90, 20)),
            ("6", (10, 40)),
            ("7", (30, 40)),
            ("8", (50, 40)),
            ("9", (70, 40)),
            ("0", (90, 40)),
        ),
    )
    enviar_pin_cliente(entrada, relogio, "130", layout)
    assert entrada.cliques == [(10, 20), (50, 20), (90, 40)]
    assert relogio.dormidas == [0.13, 0.13, 0.13]


def test_enviar_pin_cliente_rejeita_layout_incompleto_ou_digito_ausente() -> None:
    with pytest.raises(ValueError, match="teclado PIN incompleto"):
        enviar_pin_cliente(EntradaFalsa(), RelogioFalso(), "1234", LayoutPin("123", "45"))
    layout = LayoutPin("12345", "67890", mapa=(("1", (10, 20)),))
    with pytest.raises(ValueError, match="digito ausente no teclado"):
        enviar_pin_cliente(EntradaFalsa(), RelogioFalso(), "2", layout)
