"""Rota fixa da visibilidade: spawn oficial de Armia -> portal -> Noatum -> portal."""

from __future__ import annotations

from dataclasses import dataclass

Faixa = tuple[int, int, int, int]

SPAWN_ARMIA: tuple[int, int] = (2096, 2096)
FAIXA_PORTAL_ARMIA: Faixa = (2116, 2119, 2100, 2103)
ETAPAS_ARMIA: tuple[Faixa, ...] = (
    (2098, 2102, 2089, 2093),
    (2102, 2106, 2082, 2086),
    (2108, 2114, 2085, 2090),
    (2108, 2113, 2091, 2095),
    (2112, 2118, 2095, 2099),
    (2118, 2119, 2100, 2101),
)
DESTINO_NOATUM: tuple[int, int] = (1044, 1724)
FAIXA_PORTAL_NOATUM: Faixa = (1044, 1047, 1724, 1727)
DESTINO_ARMIA: tuple[int, int] = (2116, 2100)
CENTRO_PERSONAGEM: tuple[int, int] = (405, 270)
PIXELS_X_POR_DX = 36.6667
PIXELS_X_POR_DY = -16
PIXELS_Y_POR_DX = -2.5
PIXELS_Y_POR_DY = -7.5
LIMITE_CLIQUE_X = 200
LIMITE_CLIQUE_Y = 150
PASSO_MINIMO_PX = 45
LIMITE_AREA_X: tuple[int, int] = (40, 760)
LIMITE_AREA_Y: tuple[int, int] = (40, 560)


@dataclass(frozen=True, slots=True)
class FaseRota:
    """Trecho determinístico da rota de visibilidade."""

    nome: str
    origem: tuple[int, int]
    faixa: Faixa
    destino_teleporte: tuple[int, int]


FASES_ROTA: tuple[FaseRota, ...] = (
    FaseRota("armia", SPAWN_ARMIA, FAIXA_PORTAL_ARMIA, DESTINO_NOATUM),
    FaseRota("noatum", DESTINO_NOATUM, FAIXA_PORTAL_NOATUM, DESTINO_ARMIA),
)


def fase_por_nome(nome: str) -> FaseRota:
    """Devolve a fase `armia` ou `noatum`; nome fora disso e erro de uso."""
    for fase in FASES_ROTA:
        if fase.nome == nome:
            return fase
    raise ValueError(f"fase de rota invalida: {nome}")


def dentro_da_faixa(x: int, y: int, faixa: Faixa) -> bool:
    x_min, x_max, y_min, y_max = faixa
    return x_min <= x <= x_max and y_min <= y <= y_max


def distancia_faixa(x: int, y: int, faixa: Faixa) -> int:
    x_min, x_max, y_min, y_max = faixa
    return max(x_min - x, x - x_max, 0) + max(y_min - y, y - y_max, 0)


def alvo_mais_proximo(x: int, y: int, faixa: Faixa) -> tuple[int, int]:
    """Ponto da faixa mais perto da posicao atual (fora ou dentro)."""
    x_min, x_max, y_min, y_max = faixa
    return (max(x_min, min(x, x_max)), max(y_min, min(y, y_max)))


def _limitar(valor: float, minimo: float, maximo: float) -> float:
    return max(minimo, min(valor, maximo))


def ponto_de_clique(
    x: int,
    y: int,
    faixa: Faixa,
    *,
    centro: tuple[int, int] = CENTRO_PERSONAGEM,
    escala: float = 1.0,
) -> tuple[int, int]:
    """Converte a diferenca ate a faixa num clique de eixo na area do cliente.

    A rota e deterministica: o ponto sai da posicao atual e do alvo, sem grade de
    pontos. A projecao isometrica foi calibrada na run 18 (clique relativo
    `(30,-45)` a partir de `2113,2098` levou A a `2116,2103`):
    `px = 36,67*dx - 16*dy` e `py = -2,5*dx - 7,5*dy`.
    """
    alvo_x, alvo_y = alvo_mais_proximo(x, y, faixa)
    dx = alvo_x - x
    dy = alvo_y - y
    px = float(dx * PIXELS_X_POR_DX + dy * PIXELS_X_POR_DY)
    py = float(dx * PIXELS_Y_POR_DX + dy * PIXELS_Y_POR_DY)
    fator = 1.0
    if abs(px) > LIMITE_CLIQUE_X:
        fator = min(fator, LIMITE_CLIQUE_X / abs(px))
    if abs(py) > LIMITE_CLIQUE_Y:
        fator = min(fator, LIMITE_CLIQUE_Y / abs(py))
    px *= fator
    py *= fator
    maior = max(abs(px), abs(py))
    if 0 < maior < PASSO_MINIMO_PX:
        ampliacao = PASSO_MINIMO_PX / maior
        px *= ampliacao
        py *= ampliacao
    px *= escala
    py *= escala
    tela_x = _limitar(centro[0] + px, *LIMITE_AREA_X)
    tela_y = _limitar(centro[1] + py, *LIMITE_AREA_Y)
    return (round(tela_x), round(tela_y))
