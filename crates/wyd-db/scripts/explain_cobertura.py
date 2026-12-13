#!/usr/bin/env python3
"""Mede o plano de todas as leituras SQL embutidas no crate.

O script extrai literais de `sqlx::query*` que começam com `SELECT` ou `WITH`,
conta os parâmetros `$n`, prepara cada leitura com `NULL` e roda
`EXPLAIN (ANALYZE, BUFFERS, COSTS OFF)` no banco de desenvolvimento.
Leituras que o PostgreSQL não consegue preparar com `NULL` são reportadas como
`PREPARE_FALHOU`, não escondidas.
"""

from __future__ import annotations

import pathlib
import re
import subprocess
import sys

RAIZ = pathlib.Path(__file__).resolve().parents[1]
LITERAL = re.compile(
    r"sqlx::(?:query|query_scalar|query_as)(?:_as)?\s*\(\s*"
    r'"((?:[^"\\]|\\.)*)"',
    re.DOTALL,
)
PARAM = re.compile(r"\$(\d+)")
CONCAT = re.compile(r"concat!\((.*?)\n\);", re.DOTALL)
MACRO = re.compile(r"\w+!\(\s*\"[^\"]*\"\s*\)")
PARTE = re.compile(r'"((?:[^"\\]|\\.)*)"', re.DOTALL)


def desescapar(texto: str) -> str:
    trocas = {
        "\\\n": "",
        "\\n": "\n",
        "\\r": "\r",
        "\\t": "\t",
        '\\"': '"',
        "\\'": "'",
        "\\\\": "\\",
    }
    saida = []
    i = 0
    while i < len(texto):
        if texto[i] == "\\" and i + 1 < len(texto):
            par = texto[i : i + 2]
            if par in trocas:
                saida.append(trocas[par])
                i += 2
                continue
        saida.append(texto[i])
        i += 1
    return "".join(saida)


def leituras() -> list[tuple[str, str, int]]:
    vistas: set[str] = set()
    resultado = []
    for caminho in sorted((RAIZ / "src").rglob("*.rs")):
        fonte = caminho.read_text(encoding="utf-8")
        candidatos = [achado.group(1) for achado in LITERAL.finditer(fonte)]
        candidatos.extend(
            "".join(PARTE.findall(MACRO.sub('"NULL"', bloco)))
            for bloco in CONCAT.findall(fonte)
        )
        for bruto in candidatos:
            sql = desescapar(bruto).strip()
            if not re.match(r"^(SELECT|WITH)\b", sql, re.IGNORECASE):
                continue
            if "{" in sql or "}" in sql or sql in vistas:
                continue
            vistas.add(sql)
            parametros = [int(n) for n in PARAM.findall(sql)]
            resultado.append((str(caminho.relative_to(RAIZ)), sql, max(parametros, default=0)))
    return resultado


def main() -> int:
    consultas = leituras()
    linhas = ["\\set ON_ERROR_STOP off", "\\pset tuples_only on"]
    for indice, (_, sql, quantidade) in enumerate(consultas, start=1):
        nome = f"audit_{indice}"
        linhas.append(f"PREPARE {nome} AS {sql};")
        nulos = ", ".join(["NULL"] * quantidade)
        chamada = f"{nome}({nulos})" if quantidade else nome
        linhas.append(f"EXPLAIN (ANALYZE, BUFFERS, COSTS OFF) EXECUTE {chamada};")
        linhas.append(f"DEALLOCATE {nome};")
    entrada = "\n".join(linhas) + "\n"
    comando = [
        "docker",
        "compose",
        "exec",
        "-T",
        "db",
        "psql",
        "-U",
        "wyd",
        "-d",
        "wyd",
        "-X",
        "-q",
        "-A",
        "-t",
        "-f",
        "-",
    ]
    saida = subprocess.run(
        comando,
        input=entrada,
        text=True,
        capture_output=True,
        cwd=RAIZ.parent.parent,
        check=False,
    )
    print(saida.stdout)
    if saida.stderr:
        print(saida.stderr, file=sys.stderr)
    erros = saida.stderr.count("ERROR:") + saida.stdout.count("ERROR:")
    print(
        f"medidas: {len(consultas)} leituras, {erros} falha(s) de PREPARE/EXPLAIN",
        file=sys.stderr,
    )
    return 0 if erros == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
