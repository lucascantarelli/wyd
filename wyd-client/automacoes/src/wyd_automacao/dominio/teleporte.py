"""Regras puras da navegacao e do teleporte da visibilidade."""

from __future__ import annotations

import re
from collections.abc import Iterable
from dataclasses import dataclass

PONTOS_NAVEGACAO_GROSSEIROS: tuple[tuple[int, int], ...] = (
    (520, 260),
    (280, 260),
    (400, 380),
    (400, 140),
    (520, 380),
    (280, 140),
    (280, 380),
    (520, 140),
    (650, 260),
    (150, 260),
    (400, 470),
    (400, 50),
)
PONTOS_NAVEGACAO_FINOS: tuple[tuple[int, int], ...] = (
    (440, 260),
    (360, 260),
    (400, 300),
    (400, 220),
    (460, 300),
    (340, 220),
    (340, 300),
    (460, 220),
    (425, 260),
    (375, 260),
    (400, 285),
    (400, 235),
    (440, 285),
    (360, 235),
    (360, 285),
    (440, 235),
)


@dataclass(frozen=True, slots=True)
class UltimaPosicaoVis:
    """Ultima posicao conhecida no log do canal para uma sessao."""

    ok: bool
    x: int
    y: int
    linha: str


def ultima_posicao_vis(linhas: Iterable[str], sessao_id: int) -> UltimaPosicaoVis:
    """Reproduz `Get-UltimaPosicaoVis` para linhas de passo/teleporte/restart."""
    sessao = str(int(sessao_id))
    passo = re.compile(rf"result=passo sessao={sessao} pos_x=(-?\d+) pos_y=(-?\d+)")
    destino = re.compile(
        rf"result=(?:teleporte|restart) sessao={sessao}"
        r" pos_x=(-?\d+) pos_y=(-?\d+) destino_x=(-?\d+) destino_y=(-?\d+)"
    )
    x: int | None = None
    y: int | None = None
    linha_atual = ""
    for linha in linhas:
        achado_passo = passo.search(linha)
        if achado_passo is not None:
            x = int(achado_passo.group(1))
            y = int(achado_passo.group(2))
            linha_atual = linha
            continue
        achado_destino = destino.search(linha)
        if achado_destino is not None:
            x = int(achado_destino.group(3))
            y = int(achado_destino.group(4))
            linha_atual = linha
    if x is None or y is None:
        return UltimaPosicaoVis(ok=False, x=0, y=0, linha="")
    return UltimaPosicaoVis(ok=True, x=x, y=y, linha=linha_atual)
