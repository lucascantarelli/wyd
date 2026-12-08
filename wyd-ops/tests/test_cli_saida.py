"""A saída legível do gate trata o texto medido como texto, nunca como markup.

Rich interpreta `[nome]` como tag: sem `escape`, o problema `... contra 12
[[test]]` chegava ao terminal como `12 []` e uma chave `.vscode` como `[rust]`
sumia. O teste serializa a saída num `Console` sem terminal e compara o texto.
"""

from __future__ import annotations

import io
import unittest
from unittest import mock

from rich.console import Console

from wyd_ops import cli
from wyd_ops.console import TEMA
from wyd_ops.gate.model import CheckResult


def _console() -> tuple[Console, io.StringIO]:
    buffer = io.StringIO()
    return Console(theme=TEMA, file=buffer, force_terminal=False, highlight=False, width=200), buffer


def _saida(resultados: list[CheckResult], detalhes: bool = False) -> str:
    console, buffer = _console()
    with mock.patch.object(cli, "saida", console):
        cli._imprimir(resultados, "fast", detalhes, 12)
    return buffer.getvalue()


class TextoDoGateTests(unittest.TestCase):
    def test_colchete_do_problema_chega_intacto(self):
        resultado = CheckResult(
            "alvos",
            False,
            "121 citação(ões) conferida(s) contra 12 `[[test]]`; 0 fora do crate",
            problems=["planejamento/x.md:3: alvo `[[test]]` inexistente"],
        )
        texto = _saida([resultado], detalhes=True)
        self.assertIn("contra 12 `[[test]]`", texto)
        self.assertIn("alvo `[[test]]` inexistente", texto)

    def test_chave_de_extensao_nao_vira_tag(self):
        resultado = CheckResult(
            "layout",
            False,
            "1 desvio",
            problems=["settings.json: `[rust]` sem `editor.defaultFormatter`"],
        )
        texto = _saida([resultado])
        self.assertIn("`[rust]` sem `editor.defaultFormatter`", texto)
        self.assertNotIn("sem `editor.defaultFormatter`", texto.replace("`[rust]` sem", ""))

    def test_detalhe_tambem_e_escapado(self):
        resultado = CheckResult(
            "testes",
            False,
            "1 desvio",
            problems=["x"],
            details=["linha com [negrito] e [[test]]"],
        )
        texto = _saida([resultado], detalhes=True)
        self.assertIn("linha com [negrito] e [[test]]", texto)

    def test_tag_propria_continua_formatando(self):
        texto = _saida([CheckResult("layout", True, "ok")])
        self.assertIn("PASS", texto)
        self.assertNotIn("[ok]", texto)
        self.assertNotIn("[/]", texto)

    def test_docs_escapam_o_problema(self):
        buffer = io.StringIO()
        console = Console(theme=TEMA, file=buffer, force_terminal=False, highlight=False, width=200)
        resultado = CheckResult("docs", False, "1 desvio", problems=["página `[[test]]` quebrada"])
        with mock.patch.object(cli, "saida", console):
            cli._mostrar_build(resultado, json_saida=False, detalhes=True)
        self.assertIn("página `[[test]]` quebrada", buffer.getvalue())


if __name__ == "__main__":
    unittest.main()
