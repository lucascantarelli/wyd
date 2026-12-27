"""Testes da aplicacao/validacao, rota fixa e base dos fluxos restart/visibilidade."""

from __future__ import annotations

from pathlib import Path

import pytest

from wyd_automacao.aplicacao.fluxo_visibilidade import _posicao_spawn_vis
from wyd_automacao.aplicacao.validacao import (
    STATUS_FALHA,
    STATUS_PASS,
    ColetorValidacao,
    campo_log,
    esperar_condicao,
    esperar_log,
    falhas_construcao,
    falhas_visibilidade,
    ler_estado_json,
    ler_log_desde,
    resumir_linhas,
)
from wyd_automacao.dominio.rota_visibilidade import (
    DESTINO_ARMIA,
    DESTINO_NOATUM,
    FAIXA_PORTAL_ARMIA,
    FAIXA_PORTAL_NOATUM,
    SPAWN_ARMIA,
    dentro_da_faixa,
    distancia_faixa,
    fase_por_nome,
    ponto_de_clique,
)


class RelogioDeTeste:
    def __init__(self) -> None:
        self.dormidas: list[float] = []

    def dormir(self, segundos: float) -> None:
        self.dormidas.append(segundos)

    def agora_utc(self) -> str:
        return "2026-12-24T12:00:00.000Z"

    def decorrido(self) -> float:
        return sum(self.dormidas)


def test_posicao_spawn_vis_aceita_spawn_e_reprova_fora_ou_ausente() -> None:
    em_cena = (
        "result=em_cena sessao=7 conta=1 personagem=4 slot=0 client_id=7 pos_x=2096 pos_y=2096"
    )
    ok, obs = _posicao_spawn_vis((em_cena,), 7, "A")
    assert ok
    assert obs == "A.pos=2096,2096"
    fora = "result=em_cena sessao=7 conta=1 personagem=4 slot=0 client_id=7 pos_x=2086 pos_y=2093"
    ok, obs = _posicao_spawn_vis((fora,), 7, "A")
    assert not ok
    assert obs == "A.pos=2086,2093"
    ok, obs = _posicao_spawn_vis(
        ("result=em_cena sessao=7 conta=1 personagem=4 slot=0 client_id=7",), 7, "B"
    )
    assert not ok
    assert "ausente" in obs


def test_coletor_adiciona_ou_falha_e_resume() -> None:
    coletor = ColetorValidacao()
    item = coletor.adicionar_ou_falhar(
        id="PRE-01", nome="pre-voo", esperado="ok", observado="ok", ok=True
    )
    assert item.status == STATUS_PASS
    assert coletor.total == 1
    assert coletor.passou == 1
    assert coletor.falhou == 0
    with pytest.raises(RuntimeError, match="PRE-02 falhou"):
        coletor.adicionar_ou_falhar(
            id="PRE-02", nome="pre-voo", esperado="ok", observado="ruim", ok=False
        )
    assert coletor.falhou == 1
    falha = coletor.falha(id="ENC-01", nome="encerramento", detalhe="erro")
    assert falha.status == STATUS_FALHA
    linhas = coletor.linhas_console()
    assert any("[PASS] PRE-01" in linha for linha in linhas)
    assert any("[FALHA] PRE-02" in linha for linha in linhas)


def test_coletor_gera_relatorio_e_resumo() -> None:
    coletor = ColetorValidacao()
    coletor.adicionar(
        id="VIS-01",
        nome="origem",
        esperado="spawn | oficial",
        observado="ok",
        status=STATUS_PASS,
        evidencia="evidencias/vis-01.png",
    )
    markdown = coletor.relatorio_md(
        titulo="Validacao",
        resumo="RESUMO total=1 PASS=1",
        extras=("## Evidencias", "- vis-01.png"),
    )
    assert "# Validacao" in markdown
    assert "| VIS-01 | PASS | origem | spawn / oficial | ok |" in markdown
    assert "## Evidencias" in markdown
    dados = coletor.resumo_dict(
        ok=True,
        erro="",
        duracao_s=1.5,
        cabecalho={"etapa": "fim"},
    )
    assert dados["ok"] is True
    assert dados["duracao_s"] == 1.5
    assert dados["etapa"] == "fim"
    assert dados["pass"] == 1
    assert dados["resultados"][0]["Evidencia"] == "evidencias/vis-01.png"


def test_campo_log_e_resumo_de_linhas() -> None:
    assert campo_log("event=pin result=ok mode=conferido", "result") == "ok"
    assert campo_log("result=aceito", "result") == "aceito"
    assert campo_log("x=1 result=ok", "result") == "ok"
    assert campo_log("event=pin", "result") == ""
    assert resumir_linhas([]) == "(sem linhas)"
    assert resumir_linhas(["a", "", "b", "c", "d"], maximo=2) == "c | d"
    assert resumir_linhas(["x" * 800]).endswith("...")


def test_predicados_de_falha_de_visibilidade() -> None:
    linhas = (
        "login result=aceito",
        "visib result=visibilidade_entrega_falhou client=1",
        "visib result=visibilidade_construcao_falhou client=2",
        "visib falhas_construcao=0",
        "visib falhas_construcao=2",
    )
    assert len(falhas_visibilidade(linhas)) == 2
    assert falhas_construcao(linhas) == ("visib falhas_construcao=2",)
    assert falhas_construcao(("visib falhas_construcao=0",)) == ()


def test_esperar_condicao_checa_antes_e_respeita_timeout() -> None:
    relogio = RelogioDeTeste()
    leituras = 0

    def condicao() -> bool:
        nonlocal leituras
        leituras += 1
        return leituras >= 3

    assert (
        esperar_condicao(condicao=condicao, timeout_s=1.0, relogio=relogio, intervalo_s=0.2) is True
    )
    assert leituras == 3
    assert relogio.dormidas == [0.2, 0.2]

    relogio_sem_condicao = RelogioDeTeste()
    assert (
        esperar_condicao(
            condicao=lambda: False,
            timeout_s=0.5,
            relogio=relogio_sem_condicao,
            intervalo_s=0.2,
        )
        is False
    )
    assert relogio_sem_condicao.dormidas == pytest.approx([0.2, 0.2, 0.1])


def test_esperar_log_e_ler_log_desde() -> None:
    log = ["linha 1"]
    relogio = RelogioDeTeste()
    assert ler_log_desde(lambda: tuple(log), 1) == ()
    assert ler_log_desde(lambda: tuple(log), 5) == ()
    log.append("login result=aceito")
    assert ler_log_desde(lambda: tuple(log), 1) == ("login result=aceito",)

    achado = esperar_log(
        ler_log=lambda: tuple(log),
        desde=0,
        padrao="result=aceito",
        timeout_s=1.0,
        relogio=relogio,
    )
    assert achado.ok is True
    assert achado.achadas == ("login result=aceito",)
    assert relogio.dormidas == []

    relogio2 = RelogioDeTeste()
    ausente = esperar_log(
        ler_log=lambda: ("nada",),
        desde=0,
        padrao="result=aceito",
        timeout_s=0.5,
        relogio=relogio2,
        intervalo_s=0.25,
    )
    assert ausente.ok is False
    assert ausente.achadas == ()


def test_ler_estado_json_tolera_invalido() -> None:
    assert ler_estado_json('{"a": 1}') == {"a": 1}
    assert ler_estado_json("nope") == {}
    assert ler_estado_json("[1, 2]") == {}


def test_rota_fixa_de_visibilidade() -> None:
    armia = fase_por_nome("armia")
    noatum = fase_por_nome("noatum")
    assert armia.origem == SPAWN_ARMIA
    assert armia.faixa == FAIXA_PORTAL_ARMIA
    assert armia.destino_teleporte == DESTINO_NOATUM
    assert noatum.origem == DESTINO_NOATUM
    assert noatum.faixa == FAIXA_PORTAL_NOATUM
    assert noatum.destino_teleporte == DESTINO_ARMIA
    assert dentro_da_faixa(1044, 1724, FAIXA_PORTAL_NOATUM) is True
    assert dentro_da_faixa(1047, 1727, FAIXA_PORTAL_NOATUM) is True
    assert dentro_da_faixa(1048, 1727, FAIXA_PORTAL_NOATUM) is False
    assert distancia_faixa(1044, 1724, FAIXA_PORTAL_NOATUM) == 0
    assert distancia_faixa(1054, 1724, FAIXA_PORTAL_NOATUM) == 7
    assert ponto_de_clique(*DESTINO_NOATUM, FAIXA_PORTAL_NOATUM) is not None
    clique = ponto_de_clique(*SPAWN_ARMIA, FAIXA_PORTAL_ARMIA)
    assert 40 <= clique[0] <= 760
    assert 40 <= clique[1] <= 560
    with pytest.raises(ValueError):
        fase_por_nome("outra")


def test_rota_pousa_no_spawn_oficial() -> None:
    assert SPAWN_ARMIA == (2096, 2096)
    assert DESTINO_NOATUM == (1044, 1724)
    assert Path(".").exists()
