import json

from wyd_automacao.dominio.relatorio import (
    linha_console,
    relatorio_markdown,
    resultados_json,
    resumo_console,
)
from wyd_automacao.dominio.resultado import ResultadoTeste, StatusTeste


def test_relatorio_markdown_escapa_celulas_e_monta_tabela() -> None:
    resultados = (
        ResultadoTeste(
            "LOG-05",
            "Login vazio",
            "ID | muito curto",
            "OCR='ID | muito curto'",
            StatusTeste.PASSOU,
            "C:\\Ev\\vazio.png",
        ),
        ResultadoTeste(
            "REC-01B",
            "Sem servidor",
            "Falha ao tentar conectar.",
            "sem mensagem",
            StatusTeste.LIMITE,
        ),
    )
    texto = relatorio_markdown(
        titulo="Testes reais do fluxo de login - cliente WYD 7662",
        execucao="2026-12-24 12:00:00",
        conjunto="ui",
        resultados=resultados,
    )
    assert texto == (
        "# Testes reais do fluxo de login - cliente WYD 7662\n"
        "\n"
        "Execucao: 2026-12-24 12:00:00 | Conjunto: ui | total=2 PASS=1 FALHA=0"
        " LIMITE=1 BLOQUEADO=0 NAO_EXECUTADO=0\n"
        "\n"
        "| ID | Teste | Esperado | Observado | Status | Evidencia |\n"
        "|---|---|---|---|---|---|\n"
        "| LOG-05 | Login vazio | ID / muito curto | OCR='ID / muito curto'"
        " | PASS | vazio.png |\n"
        "| REC-01B | Sem servidor | Falha ao tentar conectar. | sem mensagem"
        " | LIMITE |  |\n"
    )


def test_resultados_json_usa_chaves_pascal_case_do_legado() -> None:
    resultado = ResultadoTeste(
        "UI-TEC",
        "Encerramento",
        "esperado",
        "observado",
        StatusTeste.PASSOU,
        "C:\\Ev\\ficha.md",
    )
    dados = json.loads(resultados_json([resultado]))
    assert dados == [
        {
            "Id": "UI-TEC",
            "Nome": "Encerramento",
            "Esperado": "esperado",
            "Observado": "observado",
            "Status": "PASS",
            "Evidencia": "C:\\Ev\\ficha.md",
        }
    ]


def test_linha_console_e_resumo_iguais_ao_legado() -> None:
    passou = ResultadoTeste(
        "LOG-05", "Login vazio", "ID muito curto.", "OCR='ID muito curto.'", StatusTeste.PASSOU
    )
    falha = ResultadoTeste(
        "UI-ERRO",
        "Conjunto UI",
        "execucao sem erro",
        "processo nao apareceu",
        StatusTeste.FALHOU,
        "C:\\Ev\\erro-ui.png",
    )
    assert linha_console(passou) == "[PASS] LOG-05 Login vazio :: OCR='ID muito curto.'"
    assert linha_console(falha) == (
        "[FALHA] UI-ERRO Conjunto UI :: processo nao apareceu evidencia=erro-ui.png"
    )
    from wyd_automacao.dominio.resultado import ResumoResultados

    assert resumo_console(ResumoResultados.de_resultados([passou, falha])) == (
        "RESUMO total=2 PASS=1 FALHA=1 LIMITE=0 BLOQUEADO=0 NAO_EXECUTADO=0"
    )
