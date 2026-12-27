"""Operacoes puras sobre pixels de tela (metricas de cena e brilho)."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Protocol


class FontePixels(Protocol):
    """Imagem somente leitura exposta por um adaptador de tela."""

    @property
    def largura(self) -> int: ...

    @property
    def altura(self) -> int: ...

    def pixel(self, x: int, y: int) -> tuple[int, int, int]: ...


@dataclass(frozen=True, slots=True)
class MetricasCena:
    """Media, fracao de pixels escuros e quantidade de cores quantizadas."""

    media: float
    escuro: float
    cores: int


def luminancia(rgb: tuple[int, int, int]) -> float:
    """Luminancia ITU-R BT.601 usada pelo legado."""
    r, g, b = rgb
    return 0.299 * r + 0.587 * g + 0.114 * b


def soma_rgb(rgb: tuple[int, int, int]) -> int:
    return rgb[0] + rgb[1] + rgb[2]


def _passo_amostragem(tamanho: int, amostras: int) -> int:
    """Passo `[int](tamanho / amostras)` com o arredondamento do PowerShell."""
    return max(1, round(tamanho / amostras))


def _canal_quantizado(canal: int) -> int:
    """Canal `/ 32` arredondado como `[int]` no legado."""
    return round(canal / 32)


def pixel_aceso(imagem: FontePixels, x: int, y: int, *, minimo: int = 30) -> bool:
    """Confere se a soma RGB do pixel passou do limiar de carregamento."""
    return soma_rgb(imagem.pixel(x, y)) > minimo


def pixel_portal_claro(imagem: FontePixels, x: int, y: int, *, limiar: float = 180.0) -> bool:
    """Confere o pixel claro do dialogo do portal de teleporte."""
    return luminancia(imagem.pixel(x, y)) > limiar


def contar_pixels_claros(imagem: FontePixels, *, limiar: float = 180.0) -> int:
    """Conta pixels com luminancia acima do limiar (deteccao do dialogo de Restart)."""
    return sum(
        1
        for y in range(imagem.altura)
        for x in range(imagem.largura)
        if luminancia(imagem.pixel(x, y)) > limiar
    )


def metricas_cena(imagem: FontePixels) -> MetricasCena:
    """Reproduz `Get-WydCenaCliente` (amostragem 50x40)."""
    largura = imagem.largura
    altura = imagem.altura
    px = _passo_amostragem(largura, 50)
    py = _passo_amostragem(altura, 40)
    total = 0
    soma = 0
    escuros = 0
    cores: set[tuple[int, int, int]] = set()
    for y in range(0, altura, py):
        for x in range(0, largura, px):
            r, g, b = imagem.pixel(x, y)
            brilho = r + g + b
            soma += brilho
            if brilho < 75:
                escuros += 1
            cores.add((_canal_quantizado(r), _canal_quantizado(g), _canal_quantizado(b)))
            total += 1
    if total == 0:
        return MetricasCena(0.0, 0.0, 0)
    return MetricasCena(media=soma / total, escuro=escuros / total, cores=len(cores))


def diferenca_cena(antes: FontePixels, depois: FontePixels) -> float:
    """Reproduz `Get-WydDiferencaCena`: fracao de amostras muito diferentes."""
    largura = min(antes.largura, depois.largura)
    altura = min(antes.altura, depois.altura)
    if largura <= 0 or altura <= 0:
        return 0.0
    px = _passo_amostragem(largura, 50)
    py = _passo_amostragem(altura, 40)
    total = 0
    diferentes = 0
    for y in range(0, altura, py):
        for x in range(0, largura, px):
            ca = antes.pixel(x, y)
            cb = depois.pixel(x, y)
            distancia = abs(ca[0] - cb[0]) + abs(ca[1] - cb[1]) + abs(ca[2] - cb[2])
            if distancia > 60:
                diferentes += 1
            total += 1
    if total == 0:
        return 0.0
    return diferentes / total
