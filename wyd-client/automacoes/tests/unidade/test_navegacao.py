from apoio_f5 import EntradaFalsa, JanelaFalsa, RelogioFalso

from wyd_automacao.aplicacao.navegacao import navegar_ate_vis
from wyd_automacao.dominio.teleporte import (
    PONTOS_NAVEGACAO_FINOS,
    PONTOS_NAVEGACAO_GROSSEIROS,
    ultima_posicao_vis,
)


def _ponto_tela(ponto: tuple[int, int]) -> tuple[int, int]:
    return (3 + ponto[0], 26 + ponto[1])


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


def test_navegar_ate_vis_usa_pontos_e_conclui_no_alvo() -> None:
    janela = JanelaFalsa()
    relogio = RelogioFalso()
    linhas = ["result=passo sessao=7 pos_x=100 pos_y=100"]
    cliques = 0

    def ao_clicar(x: int, y: int) -> None:
        nonlocal cliques
        _ = (x, y)
        cliques += 1
        novo_x = {1: 200, 2: 350, 3: 410}[cliques]
        linhas.append(f"result=passo sessao=7 pos_x={novo_x} pos_y=100")

    entrada = EntradaFalsa(ao_clicar=ao_clicar)
    resultado = navegar_ate_vis(
        janela=janela,
        entrada=entrada,
        relogio=relogio,
        handle=10,
        ler_log=lambda: tuple(linhas),
        sessao_id=7,
        alvo_x_min=400,
        alvo_x_max=420,
        alvo_y_min=100,
        alvo_y_max=120,
    )
    assert resultado.ok
    assert (resultado.x, resultado.y) == (410, 100)
    assert resultado.cliques == 3
    assert resultado.ultimo_passo.endswith("pos_x=410 pos_y=100")
    assert janela.focos == [10, 10, 10]
    assert entrada.cliques[0] == _ponto_tela(PONTOS_NAVEGACAO_GROSSEIROS[0])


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
    assert entrada.cliques[0] == _ponto_tela(PONTOS_NAVEGACAO_GROSSEIROS[0])


def test_navegar_ate_vis_alterna_para_pontos_finos() -> None:
    janela = JanelaFalsa()
    linhas = ["result=passo sessao=7 pos_x=100 pos_y=100"]
    cliques = 0

    def ao_clicar(x: int, y: int) -> None:
        nonlocal cliques
        _ = (x, y)
        cliques += 1
        novo_x = 397 if cliques == 1 else 405
        linhas.append(f"result=passo sessao=7 pos_x={novo_x} pos_y=100")

    entrada = EntradaFalsa(ao_clicar=ao_clicar)
    resultado = navegar_ate_vis(
        janela=janela,
        entrada=entrada,
        relogio=RelogioFalso(),
        handle=10,
        ler_log=lambda: tuple(linhas),
        sessao_id=7,
        alvo_x_min=400,
        alvo_x_max=420,
        alvo_y_min=100,
        alvo_y_max=120,
    )
    assert resultado.ok
    assert resultado.cliques == 2
    assert resultado.x == 405
    assert entrada.cliques == [
        _ponto_tela(PONTOS_NAVEGACAO_GROSSEIROS[0]),
        _ponto_tela(PONTOS_NAVEGACAO_FINOS[0]),
    ]
