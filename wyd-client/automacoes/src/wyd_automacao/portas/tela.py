"""Porta de captura e persistencia de tela."""

from __future__ import annotations

from pathlib import Path
from typing import Protocol


class Imagem(Protocol):
    """Imagem somente leitura capturada de uma regiao da tela."""

    @property
    def largura(self) -> int: ...

    @property
    def altura(self) -> int: ...

    def pixel(self, x: int, y: int) -> tuple[int, int, int]: ...


class Tela(Protocol):
    """Captura tela/regiao e grava PNG com escala opcional."""

    def capturar_tela(self) -> Imagem: ...

    def capturar_regiao(self, x: int, y: int, largura: int, altura: int) -> Imagem: ...

    def salvar(self, imagem: Imagem, caminho: Path, *, escala: int = 1) -> Path: ...
