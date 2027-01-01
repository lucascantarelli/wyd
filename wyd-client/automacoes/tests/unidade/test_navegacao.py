from apoio_f5 import EntradaFalsa, JanelaFalsa, RelogioFalso

from wyd_automacao.aplicacao.navegacao import navegar_ate_vis, navegar_rota_visibilidade
from wyd_automacao.dominio.rota_visibilidade import (
    CENTRO_PERSONAGEM,
    ETAPAS_ARMIA,
    FAIXA_PORTAL_ARMIA,
    FAIXA_PORTAL_NOATUM,
    SPAWN_ARMIA,
    dentro_da_faixa,
    ponto_de_clique,
)
from wyd_automacao.dominio.teleporte import ultima_posicao_vis


def test_ultima_posicao_vis_usa_ultimo_passo_ou_destino() -> None:
    linhas = [
        "result=passo sessao=7 pos_x=10 pos_y=20",
        "result=passo sessao=8 pos_x=1 pos_y=2",
        "result=teleporte sessao=7 pos_x=30 pos_y=40 destino_x=1044 destino_y=1724",
        "result=restart sessao=7 pos_x=50 pos_y=60 destino_x=2116 destino_y=2100",
    ]
    posicao = ultima_posicao_vis(linhas, 7)
    assert posicao.ok
    assert (posicao.x, posicao.y) == (2116, 2100)
    assert posicao.linha.startswith("result=restart")
    assert not ultima_posicao_vis(linhas, 9).ok


def test_ultima_posicao_vis_usa_posicao_do_em_cena() -> None:
    linhas = [
        "result=em_cena sessao=7 conta=1 personagem=4 slot=0 client_id=7 pos_x=2096 pos_y=2096",
        "result=passo sessao=8 pos_x=1 pos_y=2",
    ]
    posicao = ultima_posicao_vis(linhas, 7)
    assert posicao.ok
    assert (posicao.x, posicao.y) == (2096, 2096)
    assert posicao.linha.startswith("result=em_cena")
    assert not ultima_posicao_vis(
        ["result=em_cena sessao=7 conta=1 personagem=4 slot=0 client_id=7"], 7
    ).ok


def test_ultima_posicao_vis_usa_teleporte_gm_confirmado() -> None:
    linhas = [
        "result=em_cena sessao=7 conta=2 personagem=1 slot=0 client_id=7 pos_x=2096 pos_y=2096",
        "result=gm_comando sessao=7 conta=2 comando=move resultado=ok x=2095 y=2050",
    ]
    posicao = ultima_posicao_vis(linhas, 7)
    assert posicao.ok
    assert (posicao.x, posicao.y) == (2095, 2050)
    assert posicao.linha.startswith("result=gm_comando")
    assert not ultima_posicao_vis(
        ["result=gm_comando sessao=7 conta=2 comando=move resultado=mundo_recusou x=1 y=2"],
        7,
    ).ok


def test_ultima_posicao_vis_usa_goto_gm_confirmado() -> None:
    linhas = [
        "result=em_cena sessao=7 conta=2 personagem=1 slot=0 client_id=7 pos_x=2096 pos_y=2096",
        "result=gm_comando sessao=7 conta=2 comando=goto resultado=ok x=2095 y=2050",
    ]
    posicao = ultima_posicao_vis(linhas, 7)
    assert posicao.ok
    assert (posicao.x, posicao.y) == (2095, 2050)
    assert posicao.linha.startswith("result=gm_comando")


def test_ponto_de_clique_deriva_do_alvo_e_respeita_limites() -> None:
    assert ponto_de_clique(2096, 2096, FAIXA_PORTAL_ARMIA) == (605, 246)
    assert ponto_de_clique(1046, 1719, FAIXA_PORTAL_NOATUM) == (325, 232)
    assert ponto_de_clique(1045, 1725, FAIXA_PORTAL_NOATUM) == CENTRO_PERSONAGEM
    assert ponto_de_clique(2096, 2096, FAIXA_PORTAL_ARMIA, centro=(700, 500)) == (760, 476)


def _mover_por_clique(
    linhas: list[str],
    sessao_id: int,
    x: int,
    y: int,
    *,
    passo_x: int,
    passo_y: int,
    centro: tuple[int, int] = CENTRO_PERSONAGEM,
) -> None:
    linhas.append(f"result=passo sessao={sessao_id} pos_x={x} pos_y={y}")


def test_rota_armia_sai_do_spawn_oficial_e_chega_ao_portal() -> None:
    janela = JanelaFalsa()
    relogio = RelogioFalso()
    sessao = 7
    x, y = SPAWN_ARMIA
    linhas = [f"result=passo sessao={sessao} pos_x={x} pos_y={y}"]
    cliques: list[tuple[int, int]] = []

    def ao_clicar(tela_x: int, tela_y: int) -> None:
        nonlocal x, y
        cliques.append((tela_x, tela_y))
        px = tela_x - 3 - CENTRO_PERSONAGEM[0]
        py = tela_y - 26 - CENTRO_PERSONAGEM[1]
        dx = (7.5 * px - 16 * py) / 315
        dy = -(2.5 * px + 36.6667 * py) / 315
        escala = max(abs(dx), abs(dy), 1.0)
        x += round(dx / escala * 2)
        y += round(dy / escala * 2)
        _mover_por_clique(linhas, sessao, x, y, passo_x=4, passo_y=1)

    resultado = navegar_rota_visibilidade(
        janela=janela,
        entrada=EntradaFalsa(ao_clicar=ao_clicar),
        relogio=relogio,
        handle=10,
        ler_log=lambda: tuple(linhas),
        sessao_id=sessao,
        fase="armia",
    )
    assert resultado.ok, resultado.motivo
    assert resultado.fase == "armia"
    assert dentro_da_faixa(resultado.x, resultado.y, FAIXA_PORTAL_ARMIA)
    assert resultado.cliques == len(cliques) > 0
    assert resultado.ultimo_passo.endswith(f"pos_x={resultado.x} pos_y={resultado.y}")
    assert janela.focos == [10] * len(cliques)


def test_rota_armia_recusa_inicio_fora_do_spawn_oficial() -> None:
    linhas = ["result=passo sessao=7 pos_x=2104 pos_y=2080"]
    resultado = navegar_rota_visibilidade(
        janela=JanelaFalsa(),
        entrada=EntradaFalsa(),
        relogio=RelogioFalso(),
        handle=10,
        ler_log=lambda: tuple(linhas),
        sessao_id=7,
        fase="armia",
        exigir_origem=True,
    )
    assert not resultado.ok
    assert "fora do spawn oficial" in resultado.motivo
    assert resultado.cliques == 0


def test_rota_armia_recusa_em_cena_fora_do_spawn_sem_cliques() -> None:
    linhas = [
        "result=em_cena sessao=7 conta=1 personagem=4 slot=0 client_id=7 pos_x=2086 pos_y=2093"
    ]
    resultado = navegar_rota_visibilidade(
        janela=JanelaFalsa(),
        entrada=EntradaFalsa(),
        relogio=RelogioFalso(),
        handle=10,
        ler_log=lambda: tuple(linhas),
        sessao_id=7,
        fase="armia",
        exigir_origem=True,
        tolerancia_origem=0,
    )
    assert not resultado.ok
    assert "fora do spawn oficial" in resultado.motivo
    assert resultado.cliques == 0


def test_rota_noatum_corrige_posicao_fora_da_faixa_do_portal() -> None:
    linhas = ["result=passo sessao=7 pos_x=1046 pos_y=1719"]
    sessao = 7
    x, y = 1046, 1719

    def ao_clicar(tela_x: int, tela_y: int) -> None:
        nonlocal x, y
        _ = tela_x
        if tela_y - 26 < CENTRO_PERSONAGEM[1] - 5:
            y += 2
        elif tela_y - 26 > CENTRO_PERSONAGEM[1] + 5:
            y -= 2
        linhas.append(f"result=passo sessao={sessao} pos_x={x} pos_y={y}")

    resultado = navegar_rota_visibilidade(
        janela=JanelaFalsa(),
        entrada=EntradaFalsa(ao_clicar=ao_clicar),
        relogio=RelogioFalso(),
        handle=10,
        ler_log=lambda: tuple(linhas),
        sessao_id=sessao,
        fase="noatum",
    )
    assert resultado.ok, resultado.motivo
    assert resultado.fase == "noatum"
    assert dentro_da_faixa(resultado.x, resultado.y, FAIXA_PORTAL_NOATUM)
    assert resultado.ultimo_passo.endswith(f"pos_x={resultado.x} pos_y={resultado.y}")


def test_rota_noatum_chegando_no_portal_conclui_sem_clique() -> None:
    linhas = ["result=teleporte sessao=7 pos_x=2116 pos_y=2100 destino_x=1044 destino_y=1724"]
    resultado = navegar_rota_visibilidade(
        janela=JanelaFalsa(),
        entrada=EntradaFalsa(),
        relogio=RelogioFalso(),
        handle=10,
        ler_log=lambda: tuple(linhas),
        sessao_id=7,
        fase="noatum",
    )
    assert resultado.ok
    assert (resultado.x, resultado.y) == (1044, 1724)
    assert resultado.cliques == 0


def test_navegar_ate_vis_sem_posicao_inicial() -> None:
    resultado = navegar_ate_vis(
        janela=JanelaFalsa(),
        entrada=EntradaFalsa(),
        relogio=RelogioFalso(),
        handle=10,
        ler_log=lambda: (),
        sessao_id=7,
        alvo_x_min=0,
        alvo_x_max=1,
        alvo_y_min=0,
        alvo_y_max=1,
    )
    assert not resultado.ok
    assert resultado.motivo == "posicao inicial desconhecida no log"
    assert resultado.cliques == 0


def test_navegar_ate_vis_para_apos_falhas() -> None:
    linhas = ["result=passo sessao=7 pos_x=100 pos_y=100"]
    entrada = EntradaFalsa()
    resultado = navegar_ate_vis(
        janela=JanelaFalsa(),
        entrada=entrada,
        relogio=RelogioFalso(),
        handle=10,
        ler_log=lambda: tuple(linhas),
        sessao_id=7,
        alvo_x_min=400,
        alvo_x_max=420,
        alvo_y_min=100,
        alvo_y_max=120,
        timeout_s=10,
        max_falhas=2,
    )
    assert not resultado.ok
    assert resultado.cliques == 2
    assert resultado.motivo == "nao chegou ao alvo em 2 cliques (pos=100,100)"
    assert len(entrada.cliques) == 2
    assert entrada.cliques == [(3 + 605, 26 + 256)] * 2


def test_passo_lento_acima_de_dois_segundos_nao_troca_rota_deterministica() -> None:
    sessao = 7
    linhas = [f"result=passo sessao={sessao} pos_x=2113 pos_y=2099"]
    cliques: list[tuple[int, int]] = []
    clique_em: list[float] = []

    class RelogioComPassoLento(RelogioFalso):
        def dormir(self, segundos: float) -> None:
            super().dormir(segundos)
            if clique_em and self.tempo >= clique_em[0] + 2.5 and len(linhas) == 1:
                linhas.append(f"result=passo sessao={sessao} pos_x=2116 pos_y=2103")

    relogio = RelogioComPassoLento()

    def ao_clicar(tela_x: int, tela_y: int) -> None:
        cliques.append((tela_x - 3, tela_y - 26))
        if not clique_em:
            clique_em.append(relogio.tempo)

    resultado = navegar_ate_vis(
        janela=JanelaFalsa(),
        entrada=EntradaFalsa(ao_clicar=ao_clicar),
        relogio=relogio,
        handle=10,
        ler_log=lambda: tuple(linhas),
        sessao_id=sessao,
        alvo_x_min=FAIXA_PORTAL_ARMIA[0],
        alvo_x_max=FAIXA_PORTAL_ARMIA[1],
        alvo_y_min=FAIXA_PORTAL_ARMIA[2],
        alvo_y_max=FAIXA_PORTAL_ARMIA[3],
    )
    assert resultado.ok, resultado.motivo
    assert cliques == [ponto_de_clique(2113, 2099, FAIXA_PORTAL_ARMIA)] * 2
    assert (520, 260) not in cliques


def test_fallback_volta_para_rota_deterministica_apos_progresso() -> None:
    sessao = 7
    x, y = 2115, 2091
    linhas = [f"result=passo sessao={sessao} pos_x={x} pos_y={y}"]
    cliques: list[tuple[int, int]] = []

    def ao_clicar(tela_x: int, tela_y: int) -> None:
        nonlocal x, y
        cliques.append((tela_x - 3, tela_y - 26))
        if len(cliques) <= 2:
            return
        if len(cliques) == 3:
            x, y = 2117, 2093
        else:
            if tela_x - 3 > CENTRO_PERSONAGEM[0] + 5:
                x += 2
            elif tela_x - 3 < CENTRO_PERSONAGEM[0] - 5:
                x -= 2
            if tela_y - 26 < CENTRO_PERSONAGEM[1] - 5:
                y += 4
            elif tela_y - 26 > CENTRO_PERSONAGEM[1] + 5:
                y -= 4
        linhas.append(f"result=passo sessao={sessao} pos_x={x} pos_y={y}")

    resultado = navegar_ate_vis(
        janela=JanelaFalsa(),
        entrada=EntradaFalsa(ao_clicar=ao_clicar),
        relogio=RelogioFalso(),
        handle=10,
        ler_log=lambda: tuple(linhas),
        sessao_id=sessao,
        alvo_x_min=2116,
        alvo_x_max=2119,
        alvo_y_min=2100,
        alvo_y_max=2103,
    )
    assert resultado.ok, resultado.motivo
    assert len(cliques) >= 4
    assert cliques[0] == cliques[1] == (298, 200)
    assert cliques[2] == (520, 260)
    assert cliques[3] == (293, 218)


def test_fallback_repete_ponto_quando_passo_nao_piora_distancia() -> None:
    sessao = 7
    x, y = 2113, 2095
    linhas = [f"result=passo sessao={sessao} pos_x={x} pos_y={y}"]
    cliques: list[tuple[int, int]] = []

    def ao_clicar(tela_x: int, tela_y: int) -> None:
        nonlocal x, y
        cliques.append((tela_x - 3, tela_y - 26))
        if len(cliques) <= 2:
            return
        if len(cliques) == 3:
            x, y = 2115, 2093
        elif len(cliques) == 4:
            x, y = 2117, 2095
        else:
            if tela_y - 26 < CENTRO_PERSONAGEM[1] - 5:
                y += 4
            elif tela_y - 26 > CENTRO_PERSONAGEM[1] + 5:
                y -= 4
        linhas.append(f"result=passo sessao={sessao} pos_x={x} pos_y={y}")

    resultado = navegar_ate_vis(
        janela=JanelaFalsa(),
        entrada=EntradaFalsa(ao_clicar=ao_clicar),
        relogio=RelogioFalso(),
        handle=10,
        ler_log=lambda: tuple(linhas),
        sessao_id=sessao,
        alvo_x_min=2116,
        alvo_x_max=2119,
        alvo_y_min=2100,
        alvo_y_max=2103,
    )
    assert resultado.ok, resultado.motivo
    assert len(cliques) >= 5
    assert cliques[0] == cliques[1] == (435, 225)
    assert cliques[2] == cliques[3] == (520, 260)
    assert cliques[4] == (325, 232)


def test_fallback_nao_retorna_a_deterministica_em_ciclo_local() -> None:
    sessao = 7
    x, y = 2121, 2104
    linhas = [f"result=passo sessao={sessao} pos_x={x} pos_y={y}"]
    cliques: list[tuple[int, int]] = []

    def ao_clicar(tela_x: int, tela_y: int) -> None:
        nonlocal x, y
        cliques.append((tela_x - 3, tela_y - 26))
        if len(cliques) == 1:
            x, y = 2122, 2104
        elif len(cliques) == 2:
            x, y = 2122, 2105
        elif len(cliques) == 3:
            x, y = 2121, 2104
        elif len(cliques) == 4:
            x, y = 2119, 2103
        linhas.append(f"result=passo sessao={sessao} pos_x={x} pos_y={y}")

    resultado = navegar_ate_vis(
        janela=JanelaFalsa(),
        entrada=EntradaFalsa(ao_clicar=ao_clicar),
        relogio=RelogioFalso(),
        handle=10,
        ler_log=lambda: tuple(linhas),
        sessao_id=sessao,
        alvo_x_min=2116,
        alvo_x_max=2119,
        alvo_y_min=2100,
        alvo_y_max=2103,
    )
    assert resultado.ok, resultado.motivo
    assert len(cliques) == 4
    assert cliques[0] == (348, 282)
    assert cliques[1] == (440, 260)
    assert cliques[2] == (360, 260)
    assert cliques[3] == (360, 260)


def test_rota_armia_reta_para_portal() -> None:
    sessao = 7
    x, y = SPAWN_ARMIA
    linhas = [f"result=passo sessao={sessao} pos_x={x} pos_y={y}"]
    cliques: list[tuple[int, int]] = []

    def ao_clicar(tela_x: int, tela_y: int) -> None:
        nonlocal x, y
        cliques.append((tela_x - 3, tela_y - 26))
        px = tela_x - 3 - CENTRO_PERSONAGEM[0]
        py = tela_y - 26 - CENTRO_PERSONAGEM[1]
        dx = (7.5 * px - 16 * py) / 315
        dy = -(2.5 * px + 36.6667 * py) / 315
        escala = max(abs(dx), abs(dy), 1.0)
        x += round(dx / escala * 2)
        y += round(dy / escala * 2)
        linhas.append(f"result=passo sessao={sessao} pos_x={x} pos_y={y}")

    resultado = navegar_rota_visibilidade(
        janela=JanelaFalsa(),
        entrada=EntradaFalsa(ao_clicar=ao_clicar),
        relogio=RelogioFalso(),
        handle=10,
        ler_log=lambda: tuple(linhas),
        sessao_id=sessao,
        fase="armia",
    )
    assert resultado.ok, resultado.motivo
    assert cliques[0] == ponto_de_clique(*SPAWN_ARMIA, ETAPAS_ARMIA[0])
    assert dentro_da_faixa(resultado.x, resultado.y, FAIXA_PORTAL_ARMIA)


def test_navegar_ate_vis_nao_usa_grade_quando_ha_obstaculo() -> None:
    linhas = ["result=passo sessao=7 pos_x=100 pos_y=100"]
    entrada = EntradaFalsa()
    resultado = navegar_ate_vis(
        janela=JanelaFalsa(),
        entrada=entrada,
        relogio=RelogioFalso(),
        handle=10,
        ler_log=lambda: tuple(linhas),
        sessao_id=7,
        alvo_x_min=400,
        alvo_x_max=420,
        alvo_y_min=100,
        alvo_y_max=120,
        max_falhas=4,
    )
    assert not resultado.ok
    assert len(entrada.cliques) == 4
    assert entrada.cliques[0] == entrada.cliques[1] == (3 + 605, 26 + 256)
    assert entrada.cliques[2] == (3 + 520, 26 + 260)
    assert entrada.cliques[3] == (3 + 280, 26 + 260)
