from pathlib import Path

import pytest

from wyd_automacao.dominio.ficha import FichaCaptura, ler_ficha

FIXTURES = Path(__file__).resolve().parents[1] / "fixtures"


def test_ficha_recusa_conta_20261221() -> None:
    texto = (FIXTURES / "ficha-recusa-conta-001025-20261221.md").read_text(encoding="utf-8")
    ficha = ler_ficha(texto)
    assert ficha.sessao == "recusa-conta-001025"
    assert ficha.inicio_utc == "2026-12-21T00:10:25Z"
    assert ficha.cenario == "F-login"
    assert ficha.operador == "Automacao Dev"
    assert ficha.peer == "127.0.0.1:18281"
    assert ficha.escuta == "127.0.0.1:8281"
    assert ficha.sha_cliente_antes.startswith("04c9d2a1")
    assert ficha.sha_cliente_depois == ficha.sha_cliente_antes
    assert ficha.tamanho_cliente_depois == 2347008
    assert ficha.client_changed is False
    assert ficha.completa is False
    assert ficha.motivo == "stop"
    assert ficha.registros == 0
    assert (ficha.bytes_c2s, ficha.bytes_s2c) == (0, 0)
    assert ficha.sha_bruto == ""
    assert ficha.sha_bruto_valido is False
    assert ficha.marcas == ("capture_start", "capture_stop")


def test_ficha_cena_20261221_com_campos_completos() -> None:
    texto = (FIXTURES / "ficha-captura-cena-2026-12-21-17.md").read_text(encoding="utf-8")
    ficha = ler_ficha(texto)
    assert ficha.sessao == "captura-cena-2026-12-21-17"
    assert ficha.completa is True
    assert ficha.motivo == "stop"
    assert ficha.registros == 17
    assert (ficha.bytes_c2s, ficha.bytes_s2c) == (216, 4084)
    assert ficha.sha_bruto == "9139e777f2e78f5b1df062aeb68e28bdc6e6bab2071948bf22cd01f704d92151"
    assert ficha.sha_bruto_valido is True
    assert ficha.marcas == (
        "capture_start",
        "credencial-enviada",
        "client_connected",
        "peer_connected",
        "handshake_end",
        "resposta",
        "cena-carregada",
        "capture_stop",
    )
    assert "sim: serverlist.bin, sn.bin" in ficha.restauracao


def test_ficha_restart_20261223() -> None:
    texto = (FIXTURES / "ficha-restart-d4-152824-20261223.md").read_text(encoding="utf-8")
    ficha = ler_ficha(texto)
    assert ficha.sessao == "restart-d4-152824"
    assert ficha.inicio_utc == "2026-12-23T15:28:24Z"
    assert ficha.completa is True
    assert ficha.motivo == "stop"
    assert ficha.sha_bruto == "f41c733b60da165fce8374a1bba302d649f8c386fc13e306c3b2a1bb9235a277"
    assert ficha.sha_bruto_valido is True
    assert ficha.registros == 0


def test_ficha_ignora_secoes_extras_do_formato_real() -> None:
    texto = (
        "\ufeff# Ficha de captura\r\n\r\n"
        "| Campo | Valor |\r\n|---|---|\r\n"
        "| Completa | true |\r\n"
        "| Motivo | stop |\r\n"
        "| Bytes cliente→servidor | 5 |\r\n"
        "| Bytes servidor→cliente | 7 |\r\n"
        "| Marcas | (nenhuma) |\r\n"
        "| Descarte do bruto | 30 dias após a segunda leitura (data: ________) |\r\n"
        "\r\n## Passos do operador\r\n\r\n"
        "| Marca | O que a tela mostrava | Texto literal |\r\n|---|---|---|\r\n"
        "| `capture_start` |  |  |\r\n"
        "\r\n## Segunda leitura\r\n\r\n"
        "| Campo | Valor |\r\n|---|---|\r\n"
        "| Quem conferiu (QA) | ________ |\r\n"
    )
    ficha = ler_ficha(texto)
    assert ficha.completa is True
    assert ficha.motivo == "stop"
    assert (ficha.bytes_c2s, ficha.bytes_s2c) == (5, 7)
    assert ficha.marcas == ()


def test_ficha_vazia_usa_defaults_do_powershell() -> None:
    ficha = ler_ficha("texto sem tabela\n| fora | da tabela\n")
    assert ficha == FichaCaptura()
    assert ficha.completa is False
    assert ficha.client_changed is True
    assert ficha.motivo == ""
    assert ficha.marcas == ()


def test_ficha_variantes_de_booleano_marcas_e_campos_ascii() -> None:
    texto = (
        "| Campo | Valor |\n|---|---|\n"
        "| Completa | TRUE |\n"
        "| Motivo | peer_eof |\n"
        "| client_changed | False |\n"
        "| Registros | 3 |\n"
        "| Bytes cliente->servidor | 10 |\n"
        "| Bytes servidor->cliente | 20 |\n"
        "| Bytes extra | 30 |\n"
        "| Marcas | (nenhuma) |\n"
        "| Sessao | s1 |\n"
        "| Inicio (UTC) | 2026-12-21T00:00:00Z |\n"
        "| Cenario | F-cena |\n"
    )
    ficha = ler_ficha(texto)
    assert ficha.completa is True
    assert ficha.motivo == "peer_eof"
    assert ficha.client_changed is False
    assert ficha.registros == 3
    assert (ficha.bytes_c2s, ficha.bytes_s2c) == (10, 30)
    assert ficha.marcas == ()
    assert ficha.sessao == "s1"
    assert ficha.inicio_utc == "2026-12-21T00:00:00Z"
    assert ficha.cenario == "F-cena"


@pytest.mark.parametrize(
    "texto",
    [
        "| Campo | Valor |\n|---|---|\n| Registros | abc |\n",
        "| Campo | Valor |\n|---|---|\n| Bytes cliente->servidor | -1 |\n",
        "| Campo | Valor |\n|---|---|\n| Tamanho do cliente (depois) | x |\n",
        "| Campo | Valor |\n|---|---|\n| Tamanho do cliente (depois) | -5 |\n",
    ],
)
def test_ficha_recusa_inteiro_invalido_ou_negativo(texto: str) -> None:
    with pytest.raises(ValueError, match="valor"):
        ler_ficha(texto)


def test_ficha_sha_bruto_invalido_nao_valida() -> None:
    ficha = FichaCaptura(sha_bruto="xyz")
    assert ficha.sha_bruto_valido is False
