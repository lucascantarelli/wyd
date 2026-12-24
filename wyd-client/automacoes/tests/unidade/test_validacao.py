import pytest

from wyd_automacao.dominio.validacao import sem_bom, validar_sha256, validar_utc


def test_sem_bom_remove_apenas_o_prefixo() -> None:
    assert sem_bom("\ufeffabc") == "abc"
    assert sem_bom("abc") == "abc"
    assert sem_bom("a\ufeffb") == "a\ufeffb"


def test_validar_utc_aceita_segundos_e_fracao() -> None:
    assert validar_utc("2026-12-23T20:41:24Z") == "2026-12-23T20:41:24Z"
    assert validar_utc("2026-12-23T20:41:24.123Z", "inicio") == "2026-12-23T20:41:24.123Z"


@pytest.mark.parametrize(
    "valor",
    [
        "2026-12-23T20:41:24",
        "2026-12-23T20:41:24+00:00",
    ],
)
def test_validar_utc_recusa_sem_sufixo_z(valor: str) -> None:
    with pytest.raises(ValueError, match="sufixo Z"):
        validar_utc(valor)


def test_validar_utc_recusa_data_invalida() -> None:
    with pytest.raises(ValueError, match="ISO-8601 UTC"):
        validar_utc("2026-13-40T00:00:00Z")


def test_validar_sha256_aceita_64_hex_e_vazio_quando_permitido() -> None:
    valor = "a" * 64
    assert validar_sha256(valor) == valor
    assert validar_sha256("", permitir_vazio=True) == ""


@pytest.mark.parametrize(
    "valor",
    ["", "a" * 63, "A" * 64, "g" * 64],
)
def test_validar_sha256_recusa_formato_invalido(valor: str) -> None:
    with pytest.raises(ValueError, match="64 hex minusculos"):
        validar_sha256(valor)
