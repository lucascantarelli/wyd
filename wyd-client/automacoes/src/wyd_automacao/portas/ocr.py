"""Porta do motor de OCR de texto."""

from __future__ import annotations

from pathlib import Path
from typing import Protocol


class Ocr(Protocol):
    """Le as linhas de texto de um PNG capturado."""

    def ler_linhas(self, caminho_png: Path) -> tuple[str, ...]: ...
