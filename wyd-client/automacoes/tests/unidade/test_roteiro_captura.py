from __future__ import annotations

import pytest

from wyd_automacao.dominio.roteiro_captura import (
    ACOES_CONHECIDAS,
    CENARIOS,
    cenario_por_nome,
    recusa_no_log,
)


def test_cenarios_registrados_tem_acoes_conhecidas() -> None:
    for cenario in CENARIOS.values():
        assert set(cenario.acoes) <= set(ACOES_CONHECIDAS)
        assert cenario.nome in CENARIOS


def test_f_cena_troca_de_mapa() -> None:
    cenario = cenario_por_nome("F-cena")
    assert cenario.acoes == ("teleporte",)


def test_f_habilidades_abre_skillmaster() -> None:
    cenario = cenario_por_nome("F-habilidades")
    assert cenario.acoes == ("skillmaster",)


def test_f_gm_exercita_comandos_gm() -> None:
    cenario = cenario_por_nome("F-gm")
    assert cenario.acoes == ("gm_comandos",)


def test_cenarios_gm_recusa_save_e_relogin() -> None:
    assert cenario_por_nome("F-gm-recusa").acoes == ("gm_recusa",)
    assert cenario_por_nome("F-gm-save").acoes == ("gm_save",)
    assert cenario_por_nome("F-gm-relogin").acoes == ("gm_relogin",)


def test_cenario_desconhecido_e_erro_de_uso() -> None:
    with pytest.raises(ValueError, match="cenario sem roteiro automatico"):
        cenario_por_nome("F-troca")


def test_cenarios_em_aberto_tem_captura_base() -> None:
    for nome in (
        "F-combate",
        "F-inventario",
        "F-comercio",
        "F-quest",
        "F-chat",
        "F-cidade",
        "F-treino",
        "F-regeneracao",
        "F-arch",
        "F-pvp",
    ):
        assert cenario_por_nome(nome).acoes == ()


def test_recusa_no_log_detecta_result_recusado() -> None:
    assert recusa_no_log(["event=login result=listening", "event=login result=recusado"])
    assert not recusa_no_log(["event=login result=aceito account=teste01"])
