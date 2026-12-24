from wyd_automacao.dominio.originais import (
    HASHES_ORIGINAIS,
    NOMES_ORIGINAIS,
    estado_originais,
)
from wyd_automacao.dominio.validacao import validar_sha256


def test_hashes_originais_sao_sha256_dos_tres_arquivos() -> None:
    assert NOMES_ORIGINAIS == ("WYD.exe", "serverlist.bin", "sn.bin")
    for nome in NOMES_ORIGINAIS:
        assert validar_sha256(HASHES_ORIGINAIS[nome]) == HASHES_ORIGINAIS[nome]


def test_estado_originais_confere_cada_arquivo() -> None:
    completo = estado_originais(dict(HASHES_ORIGINAIS))
    assert completo.ok
    assert completo.wyd_original
    assert completo.serverlist_original
    assert completo.sn_original
    assert completo.cliente_hash == HASHES_ORIGINAIS["WYD.exe"]

    quebrado = estado_originais({**HASHES_ORIGINAIS, "sn.bin": "0" * 64})
    assert not quebrado.ok
    assert quebrado.wyd_original
    assert quebrado.serverlist_original
    assert not quebrado.sn_original

    vazio = estado_originais({})
    assert not vazio.ok
    assert not vazio.wyd_original
    assert vazio.cliente_hash == ""


def test_estado_originais_aceita_hashes_esperados_injetados() -> None:
    esperados = {
        "WYD.exe": "a" * 64,
        "serverlist.bin": "b" * 64,
        "sn.bin": "c" * 64,
    }
    assert estado_originais(esperados, esperados).ok
