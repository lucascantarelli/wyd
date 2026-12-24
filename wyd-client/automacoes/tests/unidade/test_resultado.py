import pytest

from wyd_automacao.dominio.resultado import ResultadoTeste, ResumoResultados, StatusTeste


def test_resultado_legado_calcula_evidencia_e_falha() -> None:
    resultado = ResultadoTeste(
        "LOG-05",
        "Login vazio",
        "ID muito curto.",
        "OCR='ID muito curto.'",
        StatusTeste.PASSOU,
        r"C:\Ev\vazio.png",
    )
    assert resultado.evidencia_nome == "vazio.png"
    assert ResultadoTeste("X", "Nome", "e", "o", StatusTeste.LIMITE).evidencia_nome == ""
    falha = ResultadoTeste.falha("UI-ERRO", "Conjunto UI", "processo nao apareceu")
    assert falha.status is StatusTeste.FALHOU
    assert falha.esperado == "execucao sem erro"
    assert falha.observado == "processo nao apareceu"


def test_resultado_valida_id_e_nome() -> None:
    with pytest.raises(ValueError, match="id nao pode ser vazio"):
        ResultadoTeste("   ", "Nome", "e", "o", StatusTeste.PASSOU)
    with pytest.raises(ValueError, match="nome nao pode ser vazio"):
        ResultadoTeste("X", "  ", "e", "o", StatusTeste.PASSOU)


def test_resumo_conta_status_e_calcula_saida() -> None:
    resultados = [
        ResultadoTeste("a", "A", "e", "o", StatusTeste.PASSOU),
        ResultadoTeste("b", "B", "e", "o", StatusTeste.FALHOU),
        ResultadoTeste("c", "C", "e", "o", StatusTeste.LIMITE),
        ResultadoTeste("d", "D", "e", "o", StatusTeste.BLOQUEADO),
        ResultadoTeste("e", "E", "e", "o", StatusTeste.NAO_EXECUTADO),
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
        [
            ResultadoTeste("a", "A", "e", "o", StatusTeste.PASSOU),
            ResultadoTeste("b", "B", "e", "o", StatusTeste.BLOQUEADO),
        ]
    )
    assert resumo.exit_code == 3
    assert ResumoResultados().exit_code == 0
