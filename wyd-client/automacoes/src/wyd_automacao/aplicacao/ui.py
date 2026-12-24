"""Acoes basicas de UI (foco, clique relativo ao cliente e campos de login)."""

from __future__ import annotations

from wyd_automacao.dominio.coordenadas import (
    C_CAMPO_ID,
    C_CAMPO_SENHA,
    C_LOGIN,
)
from wyd_automacao.dominio.login import LayoutPin
from wyd_automacao.portas.entrada import Entrada
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.relogio import Relogio


def focar(janela: Janela, relogio: Relogio, handle: int) -> None:
    """Foca a janela e espera os 200 ms de `Focus-WydJanela`."""
    janela.focar(handle)
    relogio.dormir(0.2)


def clicar_cliente(
    janela: Janela,
    entrada: Entrada,
    handle: int,
    x: int,
    y: int,
) -> None:
    """Clica em coordenada relativa a area do cliente."""
    area = janela.area_cliente(handle)
    entrada.clicar(area.x + x, area.y + y)


def limpar_campo_cliente(
    janela: Janela,
    entrada: Entrada,
    relogio: Relogio,
    handle: int,
    ponto: tuple[int, int],
) -> None:
    """Reproduz `Clear-WydCampo`: clique, END, 24 backspaces e 12 deletes."""
    clicar_cliente(janela, entrada, handle, ponto[0], ponto[1])
    relogio.dormir(0.1)
    entrada.tecla("END")
    relogio.dormir(0.05)
    entrada.tecla("BACKSPACE", 24)
    relogio.dormir(0.08)
    entrada.tecla("DELETE", 12)
    relogio.dormir(0.08)


def enviar_login_cliente(
    janela: Janela,
    entrada: Entrada,
    relogio: Relogio,
    handle: int,
    usuario: str,
    senha: str,
    *,
    enter: bool = False,
) -> None:
    """Reproduz `Send-WydLogin` com os campos ID e Senha."""
    focar(janela, relogio, handle)
    limpar_campo_cliente(janela, entrada, relogio, handle, C_CAMPO_ID)
    entrada.enviar_texto(usuario)
    relogio.dormir(0.1)
    limpar_campo_cliente(janela, entrada, relogio, handle, C_CAMPO_SENHA)
    entrada.enviar_texto(senha)
    relogio.dormir(0.1)
    if enter:
        entrada.tecla("ENTER")
    else:
        clicar_cliente(janela, entrada, handle, C_LOGIN[0], C_LOGIN[1])


def enviar_pin_cliente(
    entrada: Entrada,
    relogio: Relogio,
    pin: str,
    layout: LayoutPin,
) -> None:
    """Reproduz `Send-WydPin`: clica cada digito do PIN no teclado lido."""
    if layout.total != 10:
        raise ValueError(f"teclado PIN incompleto: {layout.total} digitos lidos")
    for caractere in pin:
        coordenada = layout.coordenada(caractere)
        if coordenada is None:
            raise ValueError(f"digito ausente no teclado: {caractere}")
        entrada.clicar(coordenada[0], coordenada[1])
        relogio.dormir(0.13)
