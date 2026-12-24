"""Adaptador de tela com mss e Pillow (captura, recorte e PNG)."""

from __future__ import annotations

import importlib
from pathlib import Path
from typing import Any, Protocol

from wyd_automacao.portas.tela import Imagem


class _BackendTela(Protocol):
    def monitor_principal(self) -> tuple[int, int, int, int]: ...

    def capturar_regiao(self, x: int, y: int, largura: int, altura: int) -> Imagem: ...

    def salvar_png(self, imagem: Imagem, caminho: Path, escala: int) -> None: ...


def _importar(nome: str, mensagem: str) -> Any:
    try:
        return importlib.import_module(nome)
    except ImportError as exc:
        raise RuntimeError(mensagem) from exc


class ImagemPilha:
    """Envolve uma imagem Pillow na porta `Imagem`."""

    def __init__(self, bruta: Any) -> None:
        self._bruta: Any = bruta

    @property
    def bruta(self) -> Any:
        return self._bruta

    @property
    def largura(self) -> int:
        return int(self._bruta.width)

    @property
    def altura(self) -> int:
        return int(self._bruta.height)

    def pixel(self, x: int, y: int) -> tuple[int, int, int]:
        valor: Any = self._bruta.getpixel((x, y))
        return (int(valor[0]), int(valor[1]), int(valor[2]))


class _BackendMss:
    def __init__(self) -> None:
        self._mss: Any = _importar("mss", "mss ausente; instale o extra windows")
        self._pil: Any = _importar("PIL.Image", "Pillow ausente; instale o extra windows")

    def monitor_principal(self) -> tuple[int, int, int, int]:
        with self._mss.mss() as captura:
            monitor = captura.monitors[1]
            return (
                int(monitor["left"]),
                int(monitor["top"]),
                int(monitor["width"]),
                int(monitor["height"]),
            )

    def capturar_regiao(self, x: int, y: int, largura: int, altura: int) -> Imagem:
        with self._mss.mss() as captura:
            tela = captura.grab(
                {
                    "left": int(x),
                    "top": int(y),
                    "width": int(largura),
                    "height": int(altura),
                }
            )
            tamanho = (int(tela.width), int(tela.height))
            bruta: Any = self._pil.frombytes("RGB", tamanho, tela.rgb)
        return ImagemPilha(bruta)

    def salvar_png(self, imagem: Imagem, caminho: Path, escala: int) -> None:
        bruta = getattr(imagem, "bruta", None)
        if bruta is None:
            raise TypeError("imagem incompativel com TelaMss")
        if escala > 1:
            largura = int(bruta.width) * escala
            altura = int(bruta.height) * escala
            bruta = bruta.resize((largura, altura), self._pil.Resampling.BICUBIC)
        caminho.parent.mkdir(parents=True, exist_ok=True)
        bruta.save(caminho, format="PNG")


class TelaMss:
    """Implementa `Tela` com captura de tela real e persistencia em PNG."""

    def __init__(self, backend: _BackendTela | None = None) -> None:
        self._backend = backend

    def _efetivo(self) -> _BackendTela:
        if self._backend is None:
            self._backend = _BackendMss()
        return self._backend

    def capturar_tela(self) -> Imagem:
        backend = self._efetivo()
        x, y, largura, altura = backend.monitor_principal()
        return backend.capturar_regiao(x, y, largura, altura)

    def capturar_regiao(self, x: int, y: int, largura: int, altura: int) -> Imagem:
        if largura <= 0 or altura <= 0:
            raise ValueError("regiao de captura invalida")
        return self._efetivo().capturar_regiao(x, y, largura, altura)

    def salvar(self, imagem: Imagem, caminho: Path, *, escala: int = 1) -> Path:
        if escala < 1:
            raise ValueError("escala deve ser positiva")
        self._efetivo().salvar_png(imagem, caminho, escala)
        return caminho
