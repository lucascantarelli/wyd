import pytest

from wyd_automacao.dominio.ocr import (
    normalizar_texto,
    similaridade,
    texto_contem,
    texto_esperado,
)


def test_normalizar_texto_remove_acento_pontuacao_e_espacos() -> None:
    assert normalizar_texto("  Usuário ou senha INCORRETOS!  ") == "usuario ou senha incorretos"
    assert normalizar_texto("Insira Nova Senha(2)") == "insira nova senha 2"
    assert normalizar_texto("Selecionar outro servidor?") == "selecionar outro servidor"
    assert normalizar_texto(None) == ""


def test_similaridade_equivale_levenshtein_normalizado() -> None:
    assert similaridade("ID muito curto.", "id muito curto") == 1.0
    assert similaridade("", "") == 1.0
    assert similaridade("abc", "") == 0.0
    assert similaridade("abc", "abd") == pytest.approx(2 / 3)


def test_texto_esperado_aceita_contem_e_aproximado_por_linha() -> None:
    assert texto_esperado("ID muito curto.", [], "ID muito curto.")
    assert texto_esperado("Erro: ID muito curto.", [], "id muito curto")
    assert texto_esperado("Mensagem qualquer", ("ID muito curto.",), "ID muito curto.")
    assert not texto_esperado("", ("ID muito curto.",), "ID muito curto.")
    assert texto_esperado("abc", [], "abd", minimo=0.5)


def test_texto_contem_tolera_acento_e_termo_vazio() -> None:
    assert texto_contem("Usuário ou senha incorretos.", "usuario ou senha")
    assert not texto_contem("Usuario ou senha incorretos.", "")
    assert not texto_contem("", "usuario")
