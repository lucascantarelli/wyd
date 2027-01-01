import json

import pytest
import structlog

from wyd_automacao.observabilidade import (
    CHAVES_SENSIVEIS,
    VALOR_REDIGIDO,
    configurar_logs,
    processador_redacao,
    redigir,
)


def test_redacao_remove_segredos_em_mapas_e_listas() -> None:
    dados = {
        "evento": "login",
        "senha": "segredo",
        "PIN": "1234",
        "lista": [{"token": "abc", "ok": True}],
        "tupla": ("publico", {"authorization": "Bearer x"}),
    }
    limpo = redigir(dados)
    assert limpo["evento"] == "login"
    assert limpo["senha"] == VALOR_REDIGIDO
    assert limpo["PIN"] == VALOR_REDIGIDO
    assert limpo["lista"][0] == {"token": VALOR_REDIGIDO, "ok": True}
    assert limpo["tupla"][1]["authorization"] == VALOR_REDIGIDO
    assert "password" in CHAVES_SENSIVEIS and "token" in CHAVES_SENSIVEIS


def test_redacao_nao_altera_primitivos() -> None:
    for valor in ("texto", 1, None, 2.5, False):
        assert redigir(valor) == valor


def test_processador_structlog_redige_evento() -> None:
    processado = processador_redacao(None, "info", {"event": "login", "senha": "x", "n": 1})
    assert processado == {"event": "login", "senha": VALOR_REDIGIDO, "n": 1}


def test_saida_json_nao_vaza_segredo(capsys: pytest.CaptureFixture[str]) -> None:
    configurar_logs(json_saida=True)
    structlog.get_logger().info("teste", senha="nao-pode-sair", toc=1)
    capturado = capsys.readouterr().out
    linha = json.loads(capturado.strip().splitlines()[-1])
    assert linha["event"] == "teste"
    assert linha["senha"] == VALOR_REDIGIDO
    assert "nao-pode-sair" not in capturado


def test_saida_humana_configura_sem_erro(capsys: pytest.CaptureFixture[str]) -> None:
    configurar_logs(json_saida=False)
    structlog.get_logger().info("teste-humano", senha="nao-pode-sair")
    capturado = capsys.readouterr().out
    assert "teste-humano" in capturado
    assert "nao-pode-sair" not in capturado
