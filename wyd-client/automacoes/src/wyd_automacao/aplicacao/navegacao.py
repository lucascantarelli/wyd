"""Navegacao por rota fixa ate a faixa do portal (sem grade de cliques)."""

from __future__ import annotations

import re
from collections.abc import Callable
from dataclasses import dataclass

from wyd_automacao.aplicacao.tempo import RelogioMedido
from wyd_automacao.aplicacao.ui import clicar_cliente, focar
from wyd_automacao.dominio.log import linhas_desde
from wyd_automacao.dominio.rota_visibilidade import (
    ETAPAS_ARMIA,
    Faixa,
    dentro_da_faixa,
    distancia_faixa,
    fase_por_nome,
    ponto_de_clique,
)
from wyd_automacao.dominio.teleporte import ultima_posicao_vis
from wyd_automacao.portas.entrada import Entrada
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.relogio import Relogio

FALHAS_SEM_PASSO_PARA_FALLBACK = 2

_PONTOS_GROSSEIROS: tuple[tuple[int, int], ...] = (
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
_PONTOS_FINOS: tuple[tuple[int, int], ...] = (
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
class ResultadoNavegacao:
    """Resultado da navegacao de uma fase da rota fixa."""

    ok: bool
    motivo: str
    cliques: int
    x: int
    y: int
    ultimo_passo: str
    fase: str = ""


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


def _aguardar_movimento(
    *,
    cron: RelogioMedido,
    ler_log: Callable[[], tuple[str, ...]],
    desde: int,
    sessao_id: int,
    prazo: float,
    alvo_final: Faixa,
    ao_ciclo: Callable[[], None] | None = None,
    espera_ociosa_s: float = 1.8,
    timeout_inicial_s: float = 2.0,
) -> list[tuple[int, int, str]]:
    padrao = re.compile(rf"result=passo sessao={int(sessao_id)} pos_x=(-?\d+) pos_y=(-?\d+)")
    achados: list[tuple[int, int, str]] = []
    inicio = cron.decorrido
    ultimo_passo_em: float | None = None
    while cron.decorrido < prazo:
        if ao_ciclo is not None:
            ao_ciclo()
        linhas = linhas_desde(tuple(ler_log()), desde).linhas
        passos: list[tuple[int, int, str]] = []
        for linha in linhas:
            if "result=passo " not in linha:
                continue
            achado = padrao.search(linha)
            if achado is not None:
                passos.append((int(achado.group(1)), int(achado.group(2)), linha))
        if len(passos) > len(achados):
            achados = passos
            ultimo_passo_em = cron.decorrido
            ux, uy, _ = achados[-1]
            if dentro_da_faixa(ux, uy, alvo_final):
                return achados
        elif achados:
            if ultimo_passo_em is not None and cron.decorrido - ultimo_passo_em >= espera_ociosa_s:
                break
        elif cron.decorrido - inicio >= timeout_inicial_s:
            break
        cron.dormir(0.25)
    return achados


def _posicao_inicial(
    linhas: tuple[str, ...],
    sessao_id: int,
    origem_esperada: tuple[int, int] | None,
    tolerancia_origem: int,
) -> tuple[bool, str, int, int, str]:
    posicao = ultima_posicao_vis(linhas, sessao_id)
    if not posicao.ok:
        return (False, "posicao inicial desconhecida no log", 0, 0, "")
    if origem_esperada is not None and (
        abs(posicao.x - origem_esperada[0]) > tolerancia_origem
        or abs(posicao.y - origem_esperada[1]) > tolerancia_origem
    ):
        return (
            False,
            f"fora do spawn oficial: pos={posicao.x},{posicao.y}"
            f" esperado={origem_esperada[0]},{origem_esperada[1]}"
            f" tolerancia={tolerancia_origem}",
            posicao.x,
            posicao.y,
            posicao.linha,
        )
    return (True, "", posicao.x, posicao.y, posicao.linha)


def _navegar_para_faixa(
    *,
    janela: Janela,
    entrada: Entrada,
    relogio: Relogio,
    handle: int,
    ler_log: Callable[[], tuple[str, ...]],
    sessao_id: int,
    faixa: Faixa,
    origem_esperada: tuple[int, int] | None,
    tolerancia_origem: int,
    timeout_s: float,
    max_falhas: int,
    fase: str = "",
    etapas: tuple[Faixa, ...] = (),
    ao_ciclo: Callable[[], None] | None = None,
    usar_fallback: bool = True,
    espera_ociosa_s: float = 1.8,
    timeout_inicial_s: float = 2.0,
) -> ResultadoNavegacao:
    linhas = tuple(ler_log())
    ok_inicial, motivo_inicial, x_atual, y_atual, ultimo_passo = _posicao_inicial(
        linhas, sessao_id, origem_esperada, tolerancia_origem
    )
    if not ok_inicial:
        return ResultadoNavegacao(
            ok=False,
            motivo=motivo_inicial,
            cliques=0,
            x=x_atual,
            y=y_atual,
            ultimo_passo=ultimo_passo,
            fase=fase,
        )
    cron = RelogioMedido(relogio)
    cliques = 0
    falhas = 0
    falhas_sem_passo = 0
    usar_alternativa = False
    indice_alternativa = 0
    alvos = (*etapas, faixa)
    indice_alvo = 0
    alvo_atual = alvos[indice_alvo]
    melhor_distancia = distancia_faixa(x_atual, y_atual, alvo_atual)
    while cron.decorrido < timeout_s:
        if ao_ciclo is not None:
            ao_ciclo()
        if dentro_da_faixa(x_atual, y_atual, alvo_atual):
            if indice_alvo == len(alvos) - 1:
                return ResultadoNavegacao(
                    ok=True,
                    motivo="",
                    cliques=cliques,
                    x=x_atual,
                    y=y_atual,
                    ultimo_passo=ultimo_passo,
                    fase=fase,
                )
            indice_alvo += 1
            alvo_atual = alvos[indice_alvo]
            melhor_distancia = distancia_faixa(x_atual, y_atual, alvo_atual)
            usar_alternativa = False
            indice_alternativa = 0
            falhas = 0
        distancia = distancia_faixa(x_atual, y_atual, alvo_atual)
        if usar_alternativa:
            lista = _PONTOS_FINOS if distancia <= 6 else _PONTOS_GROSSEIROS
            ponto_x, ponto_y = lista[indice_alternativa % len(lista)]
        else:
            ponto_x, ponto_y = ponto_de_clique(x_atual, y_atual, alvo_atual)
        antes = len(tuple(ler_log()))
        focar(janela, cron, handle)
        clicar_cliente(janela, entrada, handle, ponto_x, ponto_y)
        cliques += 1
        passos = _aguardar_movimento(
            cron=cron,
            ler_log=ler_log,
            desde=antes,
            sessao_id=sessao_id,
            prazo=min(timeout_s, cron.decorrido + 14.0),
            alvo_final=faixa,
            ao_ciclo=ao_ciclo,
            espera_ociosa_s=espera_ociosa_s,
            timeout_inicial_s=timeout_inicial_s,
        )
        if not passos:
            falhas += 1
            falhas_sem_passo += 1
            if usar_alternativa:
                indice_alternativa += 1
            elif usar_fallback and falhas_sem_passo >= FALHAS_SEM_PASSO_PARA_FALLBACK:
                usar_alternativa = True
        else:
            falhas_sem_passo = 0
            ultimo_passo = passos[-1][2]
            x_antes, y_antes = x_atual, y_atual
            x_atual, y_atual = passos[-1][0], passos[-1][1]
            avancou_etapa = False
            while indice_alvo < len(alvos) - 1 and dentro_da_faixa(
                x_atual, y_atual, alvos[indice_alvo]
            ):
                indice_alvo += 1
                alvo_atual = alvos[indice_alvo]
                melhor_distancia = distancia_faixa(x_atual, y_atual, alvo_atual)
                usar_alternativa = False
                indice_alternativa = 0
                falhas = 0
                falhas_sem_passo = 0
                avancou_etapa = True
            if indice_alvo == len(alvos) - 1 and dentro_da_faixa(x_atual, y_atual, alvo_atual):
                return ResultadoNavegacao(
                    ok=True,
                    motivo="",
                    cliques=cliques,
                    x=x_atual,
                    y=y_atual,
                    ultimo_passo=ultimo_passo,
                    fase=fase,
                )
            if not avancou_etapa:
                distancia_antes = distancia_faixa(x_antes, y_antes, alvo_atual)
                nova_distancia = distancia_faixa(x_atual, y_atual, alvo_atual)
                if nova_distancia < distancia_antes:
                    falhas = 0
                    if nova_distancia < melhor_distancia:
                        melhor_distancia = nova_distancia
                        usar_alternativa = False
                        indice_alternativa = 0
                else:
                    falhas += 1
                    if usar_alternativa:
                        if nova_distancia > distancia:
                            indice_alternativa += 1
                    elif usar_fallback:
                        usar_alternativa = True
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
        fase=fase,
    )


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
    origem_esperada: tuple[int, int] | None = None,
    tolerancia_origem: int = 2,
) -> ResultadoNavegacao:
    """Vai ate a faixa alvo pela rota fixa (cliques derivados da posicao e do alvo)."""
    return _navegar_para_faixa(
        janela=janela,
        entrada=entrada,
        relogio=relogio,
        handle=handle,
        ler_log=ler_log,
        sessao_id=sessao_id,
        faixa=(alvo_x_min, alvo_x_max, alvo_y_min, alvo_y_max),
        origem_esperada=origem_esperada,
        tolerancia_origem=tolerancia_origem,
        timeout_s=timeout_s,
        max_falhas=max_falhas,
    )


def verificar_origem_vis(
    *,
    ler_log: Callable[[], tuple[str, ...]],
    sessao_id: int,
    origem_esperada: tuple[int, int],
    tolerancia: int = 2,
) -> tuple[bool, int, int]:
    """Confere se a ultima posicao do log da sessao esta no ponto de origem esperado."""
    posicao = ultima_posicao_vis(tuple(ler_log()), sessao_id)
    if not posicao.ok:
        return (False, 0, 0)
    dentro = (
        abs(posicao.x - origem_esperada[0]) <= tolerancia
        and abs(posicao.y - origem_esperada[1]) <= tolerancia
    )
    return (dentro, posicao.x, posicao.y)


def navegar_rota_visibilidade(
    *,
    janela: Janela,
    entrada: Entrada,
    relogio: Relogio,
    handle: int,
    ler_log: Callable[[], tuple[str, ...]],
    sessao_id: int,
    fase: str,
    timeout_s: float = 55.0,
    max_falhas: int = 16,
    tolerancia_origem: int = 2,
    exigir_origem: bool = False,
    ao_ciclo: Callable[[], None] | None = None,
    usar_fallback: bool = True,
    espera_ociosa_s: float = 1.8,
    timeout_inicial_s: float = 2.0,
) -> ResultadoNavegacao:
    """Executa uma fase da rota fixa: `armia` (spawn -> portal) ou `noatum` -> portal.

    Com `exigir_origem=True` na fase `armia`, a posicao inicial precisa estar no
    spawn oficial de Armia (`2096,2096`).
    """
    trecho = fase_por_nome(fase)
    origem = trecho.origem if trecho.nome == "armia" and exigir_origem else None
    return _navegar_para_faixa(
        janela=janela,
        entrada=entrada,
        relogio=relogio,
        handle=handle,
        ler_log=ler_log,
        sessao_id=sessao_id,
        faixa=trecho.faixa,
        origem_esperada=origem,
        tolerancia_origem=tolerancia_origem,
        timeout_s=timeout_s,
        max_falhas=max_falhas,
        fase=trecho.nome,
        etapas=ETAPAS_ARMIA if trecho.nome == "armia" else (),
        ao_ciclo=ao_ciclo,
        usar_fallback=usar_fallback,
        espera_ociosa_s=espera_ociosa_s,
        timeout_inicial_s=timeout_inicial_s,
    )
