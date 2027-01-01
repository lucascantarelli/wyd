import struct

import pytest

from wyd_automacao.dominio.relay import (
    TIPO_ACTION,
    TIPO_APPLYBONUS,
    TIPO_ATTACK_ONE,
    TIPO_REMOVE_MOB,
    TIPO_RESTART,
    acao_s2c,
    codificar_quadro,
    decodificar_quadro,
    descrever_direcao,
    descrever_inject,
    descrever_s2c_action,
    quadro_applybonus,
    quadros_kill,
    tabela_chaves_de_rust,
)

TABELA = tuple((indice * 7 + 3) % 256 for indice in range(512))


def test_tabela_chaves_de_rust_extrai_512_entradas() -> None:
    valores = ", ".join(f"0x{valor:02x}" for valor in TABELA)
    texto = f"const KEY_TABLE: [u8; 512] = [{valores}];\n"
    assert tabela_chaves_de_rust(texto) == TABELA


def test_tabela_chaves_de_rust_recusa_texto_invalido() -> None:
    with pytest.raises(ValueError, match="ausente"):
        tabela_chaves_de_rust("const OUTRA: u8 = 0;")
    with pytest.raises(ValueError, match="fechamento"):
        tabela_chaves_de_rust("KEY_TABLE: [u8; 512] = [0x01, 0x02")
    with pytest.raises(ValueError, match="2 entradas"):
        tabela_chaves_de_rust("KEY_TABLE: [u8; 512] = [0x01, 0x02];")


@pytest.mark.parametrize("key_word", [0x00, 0x23, 0xFF])
def test_codificar_e_decodificar_roundtrip(key_word: int) -> None:
    corpo = bytes(range(20))
    quadro = codificar_quadro(
        tipo=0x1234,
        identificador=4321,
        tick=0xDEADBEEF,
        corpo=corpo,
        key_word=key_word,
        tabela=TABELA,
    )
    assert len(quadro) == 12 + len(corpo)
    info = decodificar_quadro(quadro, TABELA)
    assert info is not None
    assert info.tamanho == len(quadro)
    assert info.key_word == key_word
    assert info.tipo == 0x1234
    assert info.identificador == 4321
    assert info.tick == 0xDEADBEEF
    assert info.claro[12:] == corpo


def test_codificar_e_decodificar_recusam_entradas_invalidas() -> None:
    with pytest.raises(ValueError, match="key_word"):
        codificar_quadro(tipo=1, identificador=2, tick=3, corpo=b"", key_word=256, tabela=TABELA)
    with pytest.raises(ValueError, match="tabela"):
        codificar_quadro(tipo=1, identificador=2, tick=3, corpo=b"", key_word=1, tabela=(1, 2))
    with pytest.raises(ValueError, match="grande demais"):
        codificar_quadro(
            tipo=1,
            identificador=2,
            tick=3,
            corpo=b"x" * 65524,
            key_word=1,
            tabela=TABELA,
        )
    assert decodificar_quadro(b"", TABELA) is None
    assert decodificar_quadro(b"\x00" * 12, (1, 2)) is None
    assert decodificar_quadro(b"\xff\xff" + b"\x00" * 10, TABELA) is None


def test_quadros_kill_tem_formato_do_legado() -> None:
    ataque, remove = quadros_kill(123, 999999, 0x23, TABELA)
    info_ataque = decodificar_quadro(ataque, TABELA)
    info_remove = decodificar_quadro(remove, TABELA)
    assert info_ataque is not None
    assert info_remove is not None
    assert info_ataque.tipo == TIPO_ATTACK_ONE
    assert info_ataque.identificador == 30000
    assert info_ataque.tamanho == 68
    assert struct.unpack_from("<i", info_ataque.claro, 12 + 4)[0] == 1000
    assert struct.unpack_from("<i", info_ataque.claro, 12 + 48)[0] == 123
    assert struct.unpack_from("<i", info_ataque.claro, 12 + 52)[0] == 999999
    assert info_remove.tipo == TIPO_REMOVE_MOB
    assert info_remove.identificador == 123
    assert info_remove.tamanho == 16
    assert info_remove.claro[12:] == struct.pack("<i", 1)


def test_quadro_applybonus_tipo_2_tem_formato_do_legado() -> None:
    quadro = quadro_applybonus(
        detail=5000,
        target_id=1036,
        client_id=115,
        key_word=0x23,
        tick=0,
        tabela=TABELA,
    )
    info = decodificar_quadro(quadro, TABELA)
    assert info is not None
    assert info.tipo == TIPO_APPLYBONUS
    assert info.identificador == 115
    assert info.tamanho == 18
    assert struct.unpack_from("<hhH", info.claro, 12) == (2, 5000, 1036)


def test_acao_s2c_e_descricoes() -> None:
    corpo = bytearray(40)
    struct.pack_into("<hhii", corpo, 0, 1050, 1706, 1, 6)
    struct.pack_into("<hh", corpo, 36, 1051, 1707)
    quadro = codificar_quadro(
        tipo=TIPO_ACTION,
        identificador=7,
        tick=99,
        corpo=bytes(corpo),
        key_word=0x35,
        tabela=TABELA,
    )
    info = decodificar_quadro(quadro, TABELA)
    assert info is not None
    assert acao_s2c(info) == (1050, 1706, 1, 6, 1051, 1707)
    assert descrever_direcao("S2C", info) == ("S2C type=0x036c id=7 size=52 kw=0x35 tick=99")
    assert descrever_s2c_action(info) == (
        "S2C_ACTION pos_x=1050 pos_y=1706 effect=1 speed=6 target_x=1051 target_y=1707"
    )
    assert descrever_inject("AttackOne-letal", quadro, info).startswith(
        "INJECT AttackOne-letal wire=" + quadro.hex() + " type=0x036c id=7 size=52 kw=0x35"
    )
    outro = decodificar_quadro(
        codificar_quadro(
            tipo=TIPO_RESTART,
            identificador=1,
            tick=0,
            corpo=b"",
            key_word=0x23,
            tabela=TABELA,
        ),
        TABELA,
    )
    assert outro is not None
    assert acao_s2c(outro) is None
    assert descrever_s2c_action(outro) is None
    assert descrever_direcao("C2S", outro) == "C2S type=0x0289 id=1 size=12 kw=0x23 tick=0"
