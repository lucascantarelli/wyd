"""Renderizacao pura de relatorios e resultados de testes de login."""

from __future__ import annotations

import json
from collections.abc import Iterable

from wyd_automacao.dominio.resultado import ResultadoTeste, ResumoResultados


def _celula(texto: str) -> str:
    return texto.replace("|", "/")


def linha_console(resultado: ResultadoTeste) -> str:
    """Reproduz a linha `[STATUS] ID Nome :: Observado evidencia=...`."""
    evidencia = f" evidencia={resultado.evidencia_nome}" if resultado.evidencia else ""
    return (
        f"[{resultado.status.value}] {resultado.id} {resultado.nome}"
        f" :: {resultado.observado}{evidencia}"
    )


def resumo_console(resumo: ResumoResultados) -> str:
    return (
        f"RESUMO total={resumo.total} PASS={resumo.passou} FALHA={resumo.falhou}"
        f" LIMITE={resumo.limite} BLOQUEADO={resumo.bloqueado}"
        f" NAO_EXECUTADO={resumo.nao_executado}"
    )


def linha_execucao(execucao: str, conjunto: str, resumo: ResumoResultados) -> str:
    return (
        f"Execucao: {execucao} | Conjunto: {conjunto} | total={resumo.total}"
        f" PASS={resumo.passou} FALHA={resumo.falhou} LIMITE={resumo.limite}"
        f" BLOQUEADO={resumo.bloqueado} NAO_EXECUTADO={resumo.nao_executado}"
    )


def relatorio_markdown(
    *,
    titulo: str,
    execucao: str,
    conjunto: str,
    resultados: Iterable[ResultadoTeste],
) -> str:
    """Monta o `relatorio.md` no formato de `Write-WydRelatorio`."""
    lista = tuple(resultados)
    resumo = ResumoResultados.de_resultados(lista)
    linhas = [
        f"# {titulo}",
        "",
        linha_execucao(execucao, conjunto, resumo),
        "",
        "| ID | Teste | Esperado | Observado | Status | Evidencia |",
        "|---|---|---|---|---|---|",
    ]
    for item in lista:
        linhas.append(
            f"| {item.id} | {item.nome} | {_celula(item.esperado)}"
            f" | {_celula(item.observado)} | {item.status.value} | {item.evidencia_nome} |"
        )
    return "\n".join(linhas) + "\n"


def resultados_json(resultados: Iterable[ResultadoTeste]) -> str:
    """Serializa `resultados.json` com as chaves PascalCase do legado."""
    dados = [
        {
            "Id": item.id,
            "Nome": item.nome,
            "Esperado": item.esperado,
            "Observado": item.observado,
            "Status": item.status.value,
            "Evidencia": item.evidencia,
        }
        for item in resultados
    ]
    return json.dumps(dados, ensure_ascii=True, indent=2) + "\n"
