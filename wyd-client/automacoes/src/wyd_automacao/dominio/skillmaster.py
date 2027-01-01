"""Skillmasters reais de Armia e o enquadramento isometrico do clique."""

from __future__ import annotations

import re
from dataclasses import dataclass

from wyd_automacao.dominio.rota_visibilidade import (
    PIXELS_X_POR_DX,
    PIXELS_X_POR_DY,
    PIXELS_Y_POR_DX,
    PIXELS_Y_POR_DY,
)


@dataclass(frozen=True, slots=True)
class NpcSkillmaster:
    """Um dos quatro Skillmasters reais dentro de Armia."""

    chave: str
    npc_id: int
    posicao: tuple[int, int]
    classe: int
    detalhe_classe: int


# ids/posicoes de content.npc_definition (merchant=19) dentro de Armia.
SKILLMASTERS_ARMIA: tuple[NpcSkillmaster, ...] = (
    NpcSkillmaster("foema", 152, (2094, 2126), 1, 5024),
    NpcSkillmaster("bm", 2786, (2077, 2123), 2, 5048),
    NpcSkillmaster("huntress", 374, (2130, 2125), 3, 5072),
    NpcSkillmaster("tk", 30, (2144, 2120), 0, 5000),
)
DESTINO_OFFSET = 3
NPC_SKILLMASTER_CLIENTE = (492, 334)
_ABORDAGENS = (
    (0, 3),
    (0, -3),
    (3, 0),
    (-3, 0),
    (0, 1),
    (0, -1),
    (1, 0),
    (-1, 0),
    (3, 3),
    (-3, 3),
    (3, -3),
    (-3, -3),
)
_RE_TARGET = re.compile(r"target=(\d+)")
_RE_CLIENT = re.compile(r"result=em_cena .*?client_id=(\d+)")


def posicao_destino(npc: NpcSkillmaster) -> tuple[int, int]:
    """Ponto de teleporte GM: tres tiles ao sul do NPC, como na calibracao."""
    return (npc.posicao[0], npc.posicao[1] + DESTINO_OFFSET)


def posicoes_abordagem(npc: NpcSkillmaster) -> tuple[tuple[int, int], ...]:
    """Posicoes candidatas ao redor do NPC, comecando pela calibracao sul."""
    return tuple((npc.posicao[0] + dx, npc.posicao[1] + dy) for dx, dy in _ABORDAGENS)


def ponto_do_npc(
    x: int,
    y: int,
    *,
    destino: tuple[int, int],
    ajuste_x: int = 0,
    ajuste_y: int = 0,
) -> tuple[int, int]:
    """Calcula o clique do NPC na area cliente para a posicao atual do jogador."""
    passo_x = x - destino[0]
    passo_y = y - destino[1]
    px = float(passo_x * PIXELS_X_POR_DX + passo_y * PIXELS_X_POR_DY)
    py = float(passo_x * PIXELS_Y_POR_DX + passo_y * PIXELS_Y_POR_DY)
    tela_x = NPC_SKILLMASTER_CLIENTE[0] - px + ajuste_x
    tela_y = NPC_SKILLMASTER_CLIENTE[1] - py + ajuste_y
    return (max(40, min(round(tela_x), 760)), max(40, min(round(tela_y), 560)))


def parse_target(linha_loja: str) -> int | None:
    """Extrai o TargetID (MobID da cena) da linha `result=loja_aberta`."""
    achado = _RE_TARGET.search(linha_loja)
    return int(achado.group(1)) if achado else None


def client_id_em_cena(linhas: tuple[str, ...], sessao_servidor: int) -> int:
    """Le o client_id da ultima linha `result=em_cena` da sessao."""
    for linha in reversed(linhas):
        if "result=em_cena" in linha and f"sessao={sessao_servidor}" in linha:
            achado = _RE_CLIENT.search(linha)
            if achado:
                return int(achado.group(1))
    return sessao_servidor
