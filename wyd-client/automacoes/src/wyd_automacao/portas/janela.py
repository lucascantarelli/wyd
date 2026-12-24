"""Porta de janela do cliente/launcher."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Protocol


@dataclass(frozen=True, slots=True)
class Retangulo:
    """Area do cliente em coordenadas de tela."""

    x: int
    y: int
    largura: int
    altura: int


class Janela(Protocol):
    """Descoberta, foco e geometria de janelas nativas."""

    def principal(self, pid: int) -> int | None: ...

    def existe(self, handle: int) -> bool: ...

    def focar(self, handle: int) -> None: ...

    def area_cliente(self, handle: int) -> Retangulo: ...

    def fechar(self, handle: int) -> None: ...
