"""Adaptador de entrada via pywin32 (mouse e SendKeys)."""

from __future__ import annotations

import importlib
from typing import Any, Protocol

from wyd_automacao.adaptadores.relogio import RelogioSistema
from wyd_automacao.portas.relogio import Relogio


class _BackendEntrada(Protocol):
    def posicionar_cursor(self, x: int, y: int) -> None: ...

    def pressionar_botao(self) -> None: ...

    def soltar_botao(self) -> None: ...

    def enviar_teclas(self, texto: str) -> None: ...


def _importar(nome: str) -> Any:
    try:
        return importlib.import_module(nome)
    except ImportError as exc:
        raise RuntimeError("pywin32 ausente; instale o extra windows") from exc


def escapar_sendkeys(texto: str) -> str:
    """Equivalente a `ConvertTo-WydSendKeysTexto`."""
    resultado = texto
    resultado = resultado.replace("{", "{{}").replace("}", "{}}")
    resultado = (
        resultado.replace("+", "{+}").replace("^", "{^}").replace("%", "{%}").replace("~", "{~}")
    )
    resultado = (
        resultado.replace("(", "{(}").replace(")", "{)}").replace("[", "{[}").replace("]", "{]}")
    )
    return resultado


class _BackendEntradaWin32:
    def __init__(self) -> None:
        self._api: Any = _importar("win32api")
        self._gui: Any = _importar("win32gui")
        self._const: Any = _importar("win32con")
        self._cliente: Any = _importar("win32com.client")
        self._shell: Any = self._cliente.Dispatch("WScript.Shell")

    def posicionar_cursor(self, x: int, y: int) -> None:
        largura = self._api.GetSystemMetrics(self._const.SM_CXSCREEN)
        altura = self._api.GetSystemMetrics(self._const.SM_CYSCREEN)
        absoluto_x = round(x * 65535 / max(1, largura - 1))
        absoluto_y = round(y * 65535 / max(1, altura - 1))
        self._api.mouse_event(
            self._const.MOUSEEVENTF_MOVE | self._const.MOUSEEVENTF_ABSOLUTE,
            absoluto_x,
            absoluto_y,
            0,
            0,
        )

    def pressionar_botao(self) -> None:
        self._api.mouse_event(self._const.MOUSEEVENTF_LEFTDOWN, 0, 0, 0, 0)

    def soltar_botao(self) -> None:
        self._api.mouse_event(self._const.MOUSEEVENTF_LEFTUP, 0, 0, 0, 0)

    def enviar_teclas(self, texto: str) -> None:
        """Envia texto por SendKeys; `/` vai por WM_CHAR por causa do AltGr (ABNT2)."""
        partes = texto.split("/")
        for indice, parte in enumerate(partes):
            if parte:
                self._shell.SendKeys(parte)
            if indice < len(partes) - 1:
                hwnd = self._gui.GetForegroundWindow()
                self._api.SendMessage(hwnd, self._const.WM_CHAR, ord("/"), 1)


class EntradaWindows:
    """Implementa `Entrada` com os tempos do clique e do texto do legado."""

    def __init__(
        self,
        *,
        backend: _BackendEntrada | None = None,
        relogio: Relogio | None = None,
    ) -> None:
        self._backend = backend
        self._relogio = relogio or RelogioSistema()

    def _efetivo(self) -> _BackendEntrada:
        if self._backend is None:
            self._backend = _BackendEntradaWin32()
        return self._backend

    def clicar(self, x: int, y: int) -> None:
        backend = self._efetivo()
        backend.posicionar_cursor(x, y)
        self._relogio.dormir(0.07)
        backend.pressionar_botao()
        self._relogio.dormir(0.11)
        backend.soltar_botao()
        self._relogio.dormir(0.16)

    def enviar_texto(self, texto: str) -> None:
        self._efetivo().enviar_teclas(escapar_sendkeys(texto))

    def tecla(self, nome: str, repeticoes: int = 1) -> None:
        token = f"{{{nome}}}" if repeticoes <= 1 else f"{{{nome} {repeticoes}}}"
        self._efetivo().enviar_teclas(token)
