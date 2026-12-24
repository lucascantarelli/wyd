"""Adaptador de OCR com Windows.Media.Ocr via PyWinRT."""

from __future__ import annotations

import asyncio
import importlib
from pathlib import Path
from typing import Any, Protocol


class _BackendOcr(Protocol):
    def reconhecer(self, caminho: Path) -> tuple[str, ...]: ...


def _importar(nome: str, mensagem: str) -> Any:
    try:
        return importlib.import_module(nome)
    except ImportError as exc:
        raise RuntimeError(mensagem) from exc


class _BackendWinRt:
    def __init__(self) -> None:
        mensagem = "PyWinRT/WinRT OCR ausente; instale o extra windows"
        self._ocr: Any = _importar("winrt.windows.media.ocr", mensagem)
        self._imaging: Any = _importar("winrt.windows.graphics.imaging", mensagem)
        self._storage: Any = _importar("winrt.windows.storage", mensagem)

    async def _reconhecer(self, motor: Any, caminho: Path) -> tuple[str, ...]:
        arquivo = await self._storage.StorageFile.get_file_from_path_async(str(caminho.resolve()))
        stream = await arquivo.open_async(self._storage.FileAccessMode.READ)
        try:
            decoder = await self._imaging.BitmapDecoder.create_async(stream)
            bitmap = await decoder.get_software_bitmap_async()
            resultado = await motor.recognize_async(bitmap)
            return tuple(str(linha.text) for linha in resultado.lines)
        finally:
            fechar = getattr(stream, "close", None)
            if callable(fechar):
                fechar()

    def reconhecer(self, caminho: Path) -> tuple[str, ...]:
        motor = self._ocr.OcrEngine.try_create_from_user_profile_languages()
        if motor is None:
            raise RuntimeError("motor OCR indisponivel")
        return asyncio.run(self._reconhecer(motor, caminho))


class OcrWinRt:
    """Implementa `Ocr` com o mesmo motor Windows.Media.Ocr do legado."""

    def __init__(self, backend: _BackendOcr | None = None) -> None:
        self._backend = backend

    def _efetivo(self) -> _BackendOcr:
        if self._backend is None:
            self._backend = _BackendWinRt()
        return self._backend

    def ler_linhas(self, caminho_png: Path) -> tuple[str, ...]:
        linhas = self._efetivo().reconhecer(caminho_png)
        return tuple(str(linha) for linha in linhas)
