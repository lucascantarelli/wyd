"""Porta de entrada (mouse e teclado) do sistema operacional."""

from __future__ import annotations

from typing import Protocol


class Entrada(Protocol):
    """Clique em coordenada de tela, texto e teclas nomeadas."""

    def clicar(self, x: int, y: int) -> None: ...

    def enviar_texto(self, texto: str) -> None: ...

    def tecla(self, nome: str, repeticoes: int = 1) -> None: ...
