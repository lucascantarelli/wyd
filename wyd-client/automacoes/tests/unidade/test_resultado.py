import pytest

from wyd_automacao.dominio.resultado import ResultadoTeste, ResumoResultados, StatusTeste


def test_resumo_conta_status_e_calcula_saida() -> None:
    resultados = [
        ResultadoTeste("login-ok", StatusTeste.PASSOU),
        ResultadoTeste("login-ruim", StatusTeste.FALHOU, "senha recusada"),
        ResultadoTeste("recusa-1", StatusTeste.LIMITE),
        ResultadoTeste("bloqueado", StatusTeste.BLOQUEADO, "dependencia"),
        ResultadoTeste("futuro", StatusTeste.NAO_EXECUTADO, "fora do conjunto"),
    ]
    resumo = ResumoResultados.de_resultados(resultados)
    assert resumo.total == 5
    assert (
        resumo.passou,
        resumo.falhou,
        resumo.limite,
        resumo.bloqueado,
        resumo.nao_executado,
    ) == (1, 1, 1, 1, 1)
    assert resumo.exit_code == 1


def test_resumo_sem_falha_mas_com_bloqueio_sai_como_bloqueado() -> None:
    resumo = ResumoResultados.de_resultados(
        [ResultadoTeste("a", StatusTeste.PASSOU), ResultadoTeste("b", StatusTeste.BLOQUEADO)]
    )
    assert resumo.exit_code == 3
    assert ResumoResultados().exit_code == 0


def test_resultado_valida_caso_e_motivo() -> None:
    with pytest.raises(ValueError, match="caso nao pode ser vazio"):
        ResultadoTeste("   ", StatusTeste.PASSOU)
    with pytest.raises(ValueError, match="NAO_EXECUTADO exige detalhe"):
        ResultadoTeste("x", StatusTeste.NAO_EXECUTADO)
    assert ResultadoTeste("x", StatusTeste.LIMITE).detalhe == ""
