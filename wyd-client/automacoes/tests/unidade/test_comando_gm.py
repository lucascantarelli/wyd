from __future__ import annotations

import pytest
from apoio_f5 import EntradaFalsa, JanelaFalsa, RelogioFalso

from wyd_automacao.aplicacao.comando_gm import (
    aguardar_comando_gm,
    aguardar_recusa_gm,
    aguardar_teleporte_gm,
    destinos_notice_gm,
    enviar_comando_gm,
    formatar_comando_gm,
    linha_confirmacao_gm,
    linha_confirmacao_teleporte,
    linha_em_cena_em,
    linha_recusa_gm,
    motivo_recusa_gm,
)
from wyd_automacao.aplicacao.tempo import RelogioMedido


def test_formatar_comando_gm_monta_comando_e_recusa_aliases_e_entradas_invalidas() -> None:
    assert formatar_comando_gm("move 2095,2050") == "/gm move 2095,2050"
    for comando in ("", "   ", "/gm heal", "+teleport 2095 2050"):
        with pytest.raises(ValueError):
            formatar_comando_gm(comando)
    with pytest.raises(ValueError, match="controle"):
        formatar_comando_gm("notice linha\n+heal")
    with pytest.raises(ValueError, match="ASCII"):
        formatar_comando_gm("notice ação")
    with pytest.raises(ValueError, match="limite"):
        formatar_comando_gm("notice " + "a" * 120)


def test_enviar_comando_gm_abre_chat_digita_e_envia() -> None:
    janela = JanelaFalsa()
    entrada = EntradaFalsa()
    relogio = RelogioFalso()
    texto = enviar_comando_gm(
        janela=janela,
        entrada=entrada,
        relogio=relogio,
        handle=10,
        comando="move 2095,2050",
    )
    assert texto == "/gm move 2095,2050"
    assert janela.focos == [10]
    assert entrada.teclas == [("ENTER", 1), ("BACKSPACE", 8), ("ENTER", 1)]
    assert entrada.textos == ["/gm move 2095,2050"]
    assert relogio.dormidas == [0.2, 0.4, 0.1, 0.3, 0.8]


def test_linha_confirmacao_teleporte_exige_sessao_coordenadas_e_resultado_ok() -> None:
    linhas = (
        "result=gm_comando sessao=110 conta=2 comando=move resultado=ok x=2095 y=2050",
        "result=gm_comando sessao=111 conta=2 comando=move resultado=mundo_recusou x=2095 y=2050",
    )
    confirmada = linha_confirmacao_teleporte(linhas, desde=0, sessao=110, x=2095, y=2050)
    assert confirmada == linhas[0]
    assert linha_confirmacao_teleporte(linhas, desde=0, sessao=110, x=2095, y=2047) == ""
    assert linha_confirmacao_teleporte(linhas, desde=0, sessao=111, x=2095, y=2050) == ""
    assert linha_confirmacao_teleporte(linhas, desde=1, sessao=110, x=2095, y=2050) == ""


def test_linha_confirmacao_gm_exige_comando_sessao_e_resultado_ok() -> None:
    linhas = (
        "result=gm_comando sessao=7 conta=2 comando=heal resultado=ok",
        "result=gm_comando sessao=7 conta=2 comando=notice resultado=ok destinos=1",
        "result=gm_comando sessao=7 conta=2 comando=set resultado=erro",
        "result=gm_comando sessao=8 conta=2 comando=item resultado=ok",
    )
    assert linha_confirmacao_gm(linhas, desde=0, sessao=7, comando="heal") == linhas[0]
    assert linha_confirmacao_gm(linhas, desde=0, sessao=7, comando="notice") == linhas[1]
    assert linha_confirmacao_gm(linhas, desde=0, sessao=7, comando="set") == ""
    assert linha_confirmacao_gm(linhas, desde=0, sessao=7, comando="item") == ""
    assert linha_confirmacao_gm(linhas, desde=0, sessao=8, comando="item") == linhas[3]


def test_aguardar_comando_gm_estoura_prazo_sem_linha() -> None:
    cron = RelogioMedido(RelogioFalso())
    ok, linha = aguardar_comando_gm(
        ler_log=lambda: (),
        desde=0,
        sessao=7,
        comando="save",
        timeout_s=0.5,
        cron=cron,
    )
    assert not ok
    assert linha == ""


def test_aguardar_teleporte_gm_espera_linha_ou_estoura_prazo() -> None:
    linhas: list[str] = []
    relogio = RelogioFalso()
    cron = RelogioMedido(relogio)

    def ler_log() -> tuple[str, ...]:
        if len(relogio.dormidas) >= 2:
            linhas.append(
                "result=gm_comando sessao=7 conta=2 comando=move resultado=ok x=2095 y=2050"
            )
        return tuple(linhas)

    ok, linha = aguardar_teleporte_gm(
        ler_log=ler_log,
        desde=0,
        sessao=7,
        x=2095,
        y=2050,
        timeout_s=2.0,
        cron=cron,
    )
    assert ok
    assert "resultado=ok x=2095 y=2050" in linha

    cron2 = RelogioMedido(RelogioFalso())
    ok2, linha2 = aguardar_teleporte_gm(
        ler_log=lambda: (),
        desde=0,
        sessao=7,
        x=2095,
        y=2050,
        timeout_s=0.5,
        cron=cron2,
    )
    assert not ok2
    assert linha2 == ""


def test_linha_confirmacao_teleporte_aceita_comando_goto() -> None:
    linha = "result=gm_comando sessao=7 conta=2 comando=goto resultado=ok x=2135 y=2147"
    assert (
        linha_confirmacao_teleporte((linha,), desde=0, sessao=7, x=2135, y=2147, comando="goto")
        == linha
    )
    assert (
        linha_confirmacao_teleporte((linha,), desde=0, sessao=7, x=2135, y=2147, comando="move")
        == ""
    )


def test_linha_recusa_gm_extrai_motivo_e_ignora_outras_sessoes() -> None:
    linhas = (
        "result=gm_recusado sessao=7 motivo=flag_desligada",
        "result=gm_recusado sessao=8 conta=2 personagem=1 motivo=sem_permissao",
        "result=gm_recusado sessao=9 motivo=outro",
    )
    achada = linha_recusa_gm(linhas, desde=0, sessao=7)
    assert achada == linhas[0]
    assert motivo_recusa_gm(achada) == "flag_desligada"
    achada_b = linha_recusa_gm(linhas, desde=0, sessao=8)
    assert achada_b == linhas[1]
    assert motivo_recusa_gm(achada_b) == "sem_permissao"
    assert linha_recusa_gm(linhas, desde=0, sessao=9) == ""
    assert motivo_recusa_gm("") == ""


def test_aguardar_recusa_gm_espera_linha_ou_estoura_prazo() -> None:
    linhas: list[str] = []
    relogio = RelogioFalso()
    cron = RelogioMedido(relogio)

    def ler_log() -> tuple[str, ...]:
        if len(relogio.dormidas) >= 2:
            linhas.append("result=gm_recusado sessao=7 motivo=flag_desligada")
        return tuple(linhas)

    ok, linha = aguardar_recusa_gm(ler_log=ler_log, desde=0, sessao=7, timeout_s=2.0, cron=cron)
    assert ok
    assert "motivo=flag_desligada" in linha
    ok2, linha2 = aguardar_recusa_gm(
        ler_log=lambda: (),
        desde=0,
        sessao=7,
        timeout_s=0.5,
        cron=RelogioMedido(RelogioFalso()),
    )
    assert not ok2
    assert linha2 == ""


def test_destinos_notice_e_posicao_em_cena() -> None:
    assert destinos_notice_gm("result=gm_comando comando=notice resultado=ok destinos=2") == 2
    assert destinos_notice_gm("result=gm_comando comando=save resultado=ok") == 0
    linha = "result=em_cena sessao=9 conta=2 personagem=1 slot=0 pos_x=2135 pos_y=2147"
    assert linha_em_cena_em(linha, sessao=9, x=2135, y=2147)
    assert not linha_em_cena_em(linha, sessao=9, x=2096, y=2096)
    assert not linha_em_cena_em(linha, sessao=8, x=2135, y=2147)
