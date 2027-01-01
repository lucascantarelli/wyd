"""Regras puras da ultima posicao conhecida da visibilidade no log do canal."""

from __future__ import annotations

import re
from collections.abc import Iterable
from dataclasses import dataclass


@dataclass(frozen=True, slots=True)
class UltimaPosicaoVis:
    """Ultima posicao conhecida no log do canal para uma sessao."""

    ok: bool
    x: int
    y: int
    linha: str


def ultima_posicao_vis(linhas: Iterable[str], sessao_id: int) -> UltimaPosicaoVis:
    """Reproduz `Get-UltimaPosicaoVis` para linhas de entrada/passo/teleporte/restart."""
    sessao = str(int(sessao_id))
    entrada = re.compile(
        rf"result=em_cena sessao={sessao}(?:\s|$).*?"
        r"\bpos_x=(-?\d+) pos_y=(-?\d+)"
    )
    passo = re.compile(rf"result=passo sessao={sessao} pos_x=(-?\d+) pos_y=(-?\d+)")
    destino = re.compile(
        rf"result=(?:teleporte|restart) sessao={sessao}"
        r" pos_x=(-?\d+) pos_y=(-?\d+) destino_x=(-?\d+) destino_y=(-?\d+)"
    )
    gm_teleporte = re.compile(
        rf"result=gm_comando sessao={sessao}\b.*\bcomando=(?:move|goto) resultado=ok"
        r" (?:destinos=\d+ )?x=(-?\d+) y=(-?\d+)(?:\s|$)"
    )
    x: int | None = None
    y: int | None = None
    linha_atual = ""
    for linha in linhas:
        achado_entrada = entrada.search(linha)
        if achado_entrada is not None:
            x = int(achado_entrada.group(1))
            y = int(achado_entrada.group(2))
            linha_atual = linha
            continue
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
            continue
        achado_gm = gm_teleporte.search(linha)
        if achado_gm is not None:
            x = int(achado_gm.group(1))
            y = int(achado_gm.group(2))
            linha_atual = linha
    if x is None or y is None:
        return UltimaPosicaoVis(ok=False, x=0, y=0, linha="")
    return UltimaPosicaoVis(ok=True, x=x, y=y, linha=linha_atual)
