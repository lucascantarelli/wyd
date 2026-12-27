"""Testes da ficha inicial das quatro classes conferida pela automação real."""

from __future__ import annotations

import json
from dataclasses import replace

import pytest

from wyd_automacao.dominio.criacao_inicial import (
    FICHA_BEASTMASTER,
    FICHA_FOEMA,
    FICHA_HUNTRESS,
    FICHA_TRANSKNIGHT,
    FICHAS_INICIAIS,
    DadosIniciaisBanco,
    FichaInicial,
)


def _dados(ficha: FichaInicial) -> DadosIniciaisBanco:
    return DadosIniciaisBanco(
        vivos=1,
        classe=ficha.codigo,
        nivel=1,
        exp=0,
        ouro=5_000_000,
        hp=ficha.hp_max,
        mp=ficha.mp_max,
        hp_max=ficha.hp_max,
        mp_max=ficha.mp_max,
        ac_base=4,
        ac_atual=4,
        dano_base=5,
        dano_atual=5,
        atributos_base=ficha.atributos,
        atributos_atuais=ficha.atributos,
        itens=ficha.itens,
    )


def _json_banco(dados: DadosIniciaisBanco) -> str:
    return json.dumps(
        {
            "vivos": dados.vivos,
            "classe": dados.classe,
            "nivel": dados.nivel,
            "exp": dados.exp,
            "ouro": dados.ouro,
            "hp": dados.hp,
            "mp": dados.mp,
            "hp_max": dados.hp_max,
            "mp_max": dados.mp_max,
            "ac_base": dados.ac_base,
            "ac_atual": dados.ac_atual,
            "dano_base": dados.dano_base,
            "dano_atual": dados.dano_atual,
            "atributos_base": list(dados.atributos_base),
            "atributos_atuais": list(dados.atributos_atuais),
            "itens": [list(item) for item in dados.itens],
        }
    )


def test_fichas_iniciais_cobrem_tk_fm_bm_e_ht_na_ordem_pedida() -> None:
    assert [ficha.chave for ficha in FICHAS_INICIAIS] == ["TK", "FM", "BM", "HT"]
    assert [ficha.codigo for ficha in FICHAS_INICIAIS] == [0, 1, 2, 3]
    assert FICHA_TRANSKNIGHT.hp_max == 83
    assert FICHA_TRANSKNIGHT.mp_max == 46
    assert FICHA_TRANSKNIGHT.atributos == (8, 4, 7, 6)
    assert FICHA_FOEMA.hp_max == 61
    assert FICHA_FOEMA.mp_max == 68
    assert FICHA_FOEMA.atributos == (5, 8, 5, 5)
    assert FICHA_BEASTMASTER.hp_max == 71
    assert FICHA_BEASTMASTER.mp_max == 57
    assert FICHA_BEASTMASTER.atributos == (6, 6, 9, 5)
    assert FICHA_HUNTRESS.hp_max == 77
    assert FICHA_HUNTRESS.mp_max == 61
    assert FICHA_HUNTRESS.atributos == (8, 9, 13, 6)
    assert FICHA_TRANSKNIGHT.itens == (
        (0, 1, 1),
        (1, 1103, 1),
        (2, 1115, 1),
        (3, 1127, 1),
        (4, 1139, 1),
        (5, 1151, 1),
        (6, 861, 1),
        (16, 401, 120),
        (17, 406, 120),
        (18, 4130, 1),
        (19, 4144, 1),
        (79, 547, 1),
    )
    assert FICHA_FOEMA.itens[:7] == (
        (0, 11, 1),
        (1, 1251, 1),
        (2, 1265, 1),
        (3, 1277, 1),
        (4, 1289, 1),
        (5, 1301, 1),
        (6, 816, 1),
    )
    assert FICHA_BEASTMASTER.itens[:7] == (
        (0, 21, 1),
        (1, 1403, 1),
        (2, 1406, 1),
        (3, 1409, 1),
        (4, 1412, 1),
        (5, 1415, 1),
        (6, 861, 1),
    )
    assert FICHA_HUNTRESS.itens[:7] == (
        (0, 31, 1),
        (1, 1553, 1),
        (2, 1556, 1),
        (3, 1559, 1),
        (4, 1562, 1),
        (5, 1565, 1),
        (6, 816, 1),
    )


@pytest.mark.parametrize(
    ("ficha", "nome", "codigo", "marcador", "clique", "face"),
    [
        (FICHA_TRANSKNIGHT, "TransKnight", 0, "ransKni", (615, 259), 1),
        (FICHA_FOEMA, "Foema", 1, "oema", (475, 259), 11),
        (FICHA_BEASTMASTER, "BeastMaster", 2, "eastMaster", (335, 259), 21),
        (FICHA_HUNTRESS, "Huntress", 3, "untress", (192, 259), 31),
    ],
)
def test_ficha_inicial_tem_identidade_e_clique_medidos(
    ficha: FichaInicial,
    nome: str,
    codigo: int,
    marcador: str,
    clique: tuple[int, int],
    face: int,
) -> None:
    assert (ficha.nome, ficha.codigo, ficha.marcador_ocr, ficha.clique, ficha.face) == (
        nome,
        codigo,
        marcador,
        clique,
        face,
    )


def test_dados_iniciais_de_json_interpreta_ficha_completa() -> None:
    for ficha in FICHAS_INICIAIS:
        dados = _dados(ficha)
        assert DadosIniciaisBanco.de_json(_json_banco(dados)) == dados


@pytest.mark.parametrize(
    "bruto",
    [
        None,
        "",
        "nao-e-json",
        "[]",
        '{"vivos": 1}',
        '{"vivos": true}',
        '{"vivos": 1, "classe": "x"}',
    ],
)
def test_dados_iniciais_de_json_recusa_entrada_invalida(bruto: str | None) -> None:
    assert DadosIniciaisBanco.de_json(bruto) is None


def test_dados_iniciais_de_json_recusa_estruturas_incompletas() -> None:
    base = json.loads(_json_banco(_dados(FICHA_TRANSKNIGHT)))
    assert isinstance(base, dict)
    for chave in ("vivos", "classe", "itens", "atributos_base", "atributos_atuais"):
        quebrado = dict(base)
        quebrado.pop(chave)
        assert DadosIniciaisBanco.de_json(json.dumps(quebrado)) is None
    for chave in ("vivos", "classe", "itens", "atributos_base", "atributos_atuais"):
        for valor in (True, "x", [1, 2], {"a": 1}):
            quebrado = dict(base)
            quebrado[chave] = valor
            assert DadosIniciaisBanco.de_json(json.dumps(quebrado)) is None
    quebrado = dict(base)
    quebrado["itens"] = [[0, 1]]
    assert DadosIniciaisBanco.de_json(json.dumps(quebrado)) is None
    quebrado = dict(base)
    quebrado["itens"] = [[0, True, 1]]
    assert DadosIniciaisBanco.de_json(json.dumps(quebrado)) is None
    quebrado = dict(base)
    quebrado["atributos_base"] = [1, 2, 3, True]
    assert DadosIniciaisBanco.de_json(json.dumps(quebrado)) is None


def test_ficha_correta_nao_tem_divergencias() -> None:
    for ficha in FICHAS_INICIAIS:
        assert ficha.divergencias(_dados(ficha)) == ()


@pytest.mark.parametrize(
    ("extras", "trecho"),
    [
        ({"vivos": 2}, "vivos="),
        ({"classe": 3}, "classe="),
        ({"nivel": 2}, "nivel="),
        ({"exp": 1}, "xp="),
        ({"ouro": 1}, "ouro="),
        ({"hp": 1}, "status_hp="),
        ({"mp_max": 1}, "status_mp="),
        ({"ac_atual": 9}, "defesa="),
        ({"dano_base": 1}, "dano="),
        ({"atributos_base": (1, 2, 3, 4)}, "attrs_base="),
        ({"atributos_atuais": (1, 2, 3, 4)}, "attrs="),
        ({"itens": ()}, "itens="),
    ],
)
def test_divergencia_aponta_o_grupo_que_falhou(extras: dict[str, object], trecho: str) -> None:
    dados = replace(_dados(FICHA_TRANSKNIGHT), **extras)
    erros = FICHA_TRANSKNIGHT.divergencias(dados)
    assert any(trecho in erro for erro in erros), erros


def test_resumo_traz_status_dano_defesa_ouro_xp_nivel_e_itens() -> None:
    texto = FICHA_FOEMA.resumo(_dados(FICHA_FOEMA))
    for trecho in (
        "classe=1",
        "status=61/61,68/68",
        "attrs=5/8/5/5",
        "dano=5",
        "defesa=4",
        "ouro=5000000",
        "xp=0",
        "nivel=1",
        "itens=12",
    ):
        assert trecho in texto
