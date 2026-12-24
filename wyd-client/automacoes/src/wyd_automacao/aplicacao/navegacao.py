"""Navegacao automatica ate o portal de teleporte (Invoke-NavegarAteVis)."""

from __future__ import annotations

import re
from collections.abc import Callable
from dataclasses import dataclass

from wyd_automacao.aplicacao.tempo import RelogioMedido
from wyd_automacao.aplicacao.ui import clicar_cliente, focar
from wyd_automacao.dominio.log import linhas_desde
from wyd_automacao.dominio.teleporte import (
    PONTOS_NAVEGACAO_FINOS,
    PONTOS_NAVEGACAO_GROSSEIROS,
    ultima_posicao_vis,
)
from wyd_automacao.portas.entrada import Entrada
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.relogio import Relogio


@dataclass(frozen=True, slots=True)
class ResultadoNavegacao:
    """Resultado de `Invoke-NavegarAteVis`."""

    ok: bool
    motivo: str
    cliques: int
    x: int
    y: int
    ultimo_passo: str


def _aguardar_padrao(
    cron: RelogioMedido,
    ler_log: Callable[[], tuple[str, ...]],
    desde: int,
    padrao: re.Pattern[str],
    timeout_s: float,
) -> str | None:
    inicio = cron.decorrido
    while True:
        linhas = linhas_desde(tuple(ler_log()), desde).linhas
        achadas = [linha for linha in linhas if padrao.search(linha)]
        if achadas:
            return achadas[-1]
        if cron.decorrido - inicio >= timeout_s:
            return None
        cron.dormir(0.25)


def _distancia_ao_alvo(x: int, y: int, alvo: tuple[int, int, int, int]) -> int:
    x_min, x_max, y_min, y_max = alvo
    return max(x_min - x, x - x_max, 0) + max(y_min - y, y - y_max, 0)


def navegar_ate_vis(
    *,
    janela: Janela,
    entrada: Entrada,
    relogio: Relogio,
    handle: int,
    ler_log: Callable[[], tuple[str, ...]],
    sessao_id: int,
    alvo_x_min: int,
    alvo_x_max: int,
    alvo_y_min: int,
    alvo_y_max: int,
    timeout_s: float = 55.0,
    max_falhas: int = 16,
) -> ResultadoNavegacao:
    """Repete cliques nos pontos grosso/fino guiado por `result=passo`."""
    posicao = ultima_posicao_vis(tuple(ler_log()), sessao_id)
    if not posicao.ok:
        return ResultadoNavegacao(
            ok=False,
            motivo="posicao inicial desconhecida no log",
            cliques=0,
            x=0,
            y=0,
            ultimo_passo="",
        )
    cron = RelogioMedido(relogio)
    x_atual = posicao.x
    y_atual = posicao.y
    cliques = 0
    falhas = 0
    indice = 0
    ultimo_passo = ""
    padrao_passo = re.compile(rf"result=passo sessao={int(sessao_id)} pos_x=(-?\d+) pos_y=(-?\d+)")
    alvo = (alvo_x_min, alvo_x_max, alvo_y_min, alvo_y_max)
    while cron.decorrido < timeout_s:
        distancia = _distancia_ao_alvo(x_atual, y_atual, alvo)
        if distancia == 0:
            return ResultadoNavegacao(
                ok=True,
                motivo="",
                cliques=cliques,
                x=x_atual,
                y=y_atual,
                ultimo_passo=ultimo_passo,
            )
        pontos = PONTOS_NAVEGACAO_FINOS if distancia <= 6 else PONTOS_NAVEGACAO_GROSSEIROS
        if indice >= len(pontos):
            indice = 0
        ponto_x, ponto_y = pontos[indice]
        antes = len(tuple(ler_log()))
        focar(janela, cron, handle)
        clicar_cliente(janela, entrada, handle, ponto_x, ponto_y)
        cliques += 1
        passo = _aguardar_padrao(cron, ler_log, antes, padrao_passo, 2.0)
        if passo is None:
            indice = (indice + 1) % len(pontos)
            falhas += 1
        else:
            ultimo_passo = passo
            achado = re.search(r"pos_x=(-?\d+) pos_y=(-?\d+)", passo)
            if achado is not None:
                novo_x = int(achado.group(1))
                novo_y = int(achado.group(2))
                nova_distancia = _distancia_ao_alvo(novo_x, novo_y, alvo)
                x_atual = novo_x
                y_atual = novo_y
                if nova_distancia < distancia:
                    falhas = 0
                else:
                    indice = (indice + 1) % len(pontos)
                    falhas += 1
                if nova_distancia == 0:
                    return ResultadoNavegacao(
                        ok=True,
                        motivo="",
                        cliques=cliques,
                        x=x_atual,
                        y=y_atual,
                        ultimo_passo=ultimo_passo,
                    )
            else:
                indice = (indice + 1) % len(pontos)
                falhas += 1
        if falhas >= max_falhas:
            break
        cron.dormir(0.1)
    return ResultadoNavegacao(
        ok=False,
        motivo=f"nao chegou ao alvo em {cliques} cliques (pos={x_atual},{y_atual})",
        cliques=cliques,
        x=x_atual,
        y=y_atual,
        ultimo_passo=ultimo_passo,
    )
