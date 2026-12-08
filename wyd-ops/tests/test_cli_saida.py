"""A saída legível do CLI trata o texto medido como texto, nunca como markup.

Rich interpreta `[nome]` como tag: sem `escape`, o problema `... contra 12
[[test]]` chegava ao terminal como `12 []` e uma chave `.vscode` como `[rust]`
sumia. O teste serializa a saída num `Console` sem terminal e compara o texto.

Cada caso abaixo cobre um `saida.print`/`erros.print` que interpola texto vindo de
arquivo, repositório ou GitHub — o gate, os docs, o PR, as labels, a issue e a prova.
"""

from __future__ import annotations

import contextlib
import io
import json
import tempfile
import types
import unittest
from pathlib import Path
from unittest import mock

import typer
from rich.console import Console

from wyd_ops import cli
from wyd_ops.console import TEMA
from wyd_ops.gate import prova
from wyd_ops.gate.model import CheckResult


def _console() -> tuple[Console, io.StringIO]:
    buffer = io.StringIO()
    return Console(theme=TEMA, file=buffer, force_terminal=False, highlight=False, width=200), buffer


def _texto(funcao, *args, ambiente: dict[str, str] | None = None, **kwargs) -> str:
    """Roda a função com `saida` e `erros` presos a um buffer de texto."""
    console, buffer = _console()
    with contextlib.ExitStack() as pilha:
        pilha.enter_context(mock.patch.object(cli, "saida", console))
        pilha.enter_context(mock.patch.object(cli, "erros", console))
        if ambiente:
            pilha.enter_context(mock.patch.dict("os.environ", ambiente))
        try:
            funcao(*args, **kwargs)
        except typer.Exit:
            pass
    return buffer.getvalue()


def _prova_texto(patches: list[tuple[object, str, object]]) -> str:
    """Roda a prova com a saída presa e as dependências trocadas: `(módulo, nome, valor)`."""
    console, buffer = _console()
    with contextlib.ExitStack() as pilha:
        pilha.enter_context(mock.patch.object(prova, "saida", console))
        pilha.enter_context(mock.patch.object(prova, "erros", console))
        for alvo, nome, valor in patches:
            pilha.enter_context(mock.patch.object(alvo, nome, valor))
        prova.executar(Path("."))
    return buffer.getvalue()


MEDIDA = types.SimpleNamespace(de=lambda chave: 2, por_arquivo={}, casos_py=2)


class TextoDoGateTests(unittest.TestCase):
    def test_colchete_do_problema_chega_intacto(self):
        resultado = CheckResult(
            "alvos",
            False,
            "121 citação(ões) conferida(s) contra 12 `[[test]]`; 0 fora do crate",
            problems=["planejamento/x.md:3: alvo `[[test]]` inexistente"],
        )
        console, buffer = _console()
        with mock.patch.object(cli, "saida", console):
            cli._imprimir([resultado], "fast", False, 12)
        texto = buffer.getvalue()
        self.assertIn("contra 12 `[[test]]`", texto)
        self.assertIn("alvo `[[test]]` inexistente", texto)

    def test_chave_de_extensao_nao_vira_tag(self):
        resultado = CheckResult(
            "layout",
            False,
            "1 desvio",
            problems=["settings.json: `[rust]` sem `editor.defaultFormatter`"],
        )
        console, buffer = _console()
        with mock.patch.object(cli, "saida", console):
            cli._imprimir([resultado], "fast", False, 12)
        self.assertIn("`[rust]` sem `editor.defaultFormatter`", buffer.getvalue())

    def test_detalhe_tambem_e_escapado(self):
        resultado = CheckResult(
            "testes",
            False,
            "1 desvio",
            problems=["x"],
            details=["linha com [negrito] e [[test]]"],
        )
        console, buffer = _console()
        with mock.patch.object(cli, "saida", console):
            cli._imprimir([resultado], "fast", True, 12)
        self.assertIn("linha com [negrito] e [[test]]", buffer.getvalue())

    def test_tag_propria_continua_formatando(self):
        console, buffer = _console()
        with mock.patch.object(cli, "saida", console):
            cli._imprimir([CheckResult("layout", True, "ok")], "fast", False, 12)
        texto = buffer.getvalue()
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


class ErroDeConfiguracaoTests(unittest.TestCase):
    def test_settings_invalido_escapa_o_texto(self):
        with mock.patch.object(cli.Settings, "de", side_effect=ValueError("raiz `[[test]]` ausente")):
            texto = _texto(cli._settings, None)
        self.assertIn("raiz `[[test]]` ausente", texto)


class DominioInvalidoTests(unittest.TestCase):
    def test_nome_do_dominio_escapa_o_texto(self):
        """`selecionar` devolve o nome digitado na mensagem; aqui ele tem colchetes."""
        texto = _texto(cli.gate_check, ["nao[existe]"])
        self.assertIn("nao[existe]", texto)


class PaginasDosDocsTests(unittest.TestCase):
    def test_nome_da_pasta_escapa_o_texto(self):
        with tempfile.TemporaryDirectory() as pasta:
            raiz = Path(pasta)
            docs = raiz / "planejamento-0.1.0" / "[rust]" / "docs"
            docs.mkdir(parents=True)
            (docs / "a.md").write_text("# a\n", encoding="utf-8")
            conteudo = raiz / "wyd-docs" / "docs"
            conteudo.mkdir(parents=True)
            (conteudo / "b.md").write_text("# b\n", encoding="utf-8")
            settings = types.SimpleNamespace(planning=raiz / "planejamento-0.1.0", content=conteudo)
            with mock.patch.object(cli, "_settings", return_value=settings):
                texto = _texto(cli.docs_pages, None)
        self.assertIn("[rust]", texto)


class PrMetadataTests(unittest.TestCase):
    def test_resumo_do_pr_escapa_o_texto(self):
        plano = types.SimpleNamespace(resumo=lambda numero: f"codebuff: #{numero} → [`[area]`]")
        with mock.patch.object(cli.pr_metadata, "executar", return_value=plano):
            texto = _texto(
                cli.pr_metadata_command,
                repo="dono/repo",
                numero=7,
                dry_run=True,
                ambiente={"GITHUB_TOKEN": "token"},
            )
        self.assertIn("→ [`[area]`]", texto)


class LabelsDriftTests(unittest.TestCase):
    def test_resumo_das_labels_escapa_o_texto(self):
        relatorio = types.SimpleNamespace(
            ok=True,
            divergencias=[],
            resumo=lambda: "catálogo e repositório concordam (rótulo `[[test]]` incluso)",
        )
        with mock.patch.object(cli.labels_drift, "executar", return_value=relatorio):
            texto = _texto(
                cli.labels_drift_command,
                repo="dono/repo",
                json_saida=False,
                ambiente={"GITHUB_TOKEN": "token"},
            )
        self.assertIn("rótulo `[[test]]` incluso", texto)


class IssueStatusTests(unittest.TestCase):
    def test_erro_da_issue_escapa_o_texto(self):
        with tempfile.TemporaryDirectory() as pasta:
            evento = Path(pasta) / "evento.json"
            evento.write_text(json.dumps({"action": "opened"}), encoding="utf-8")
            ambiente = {
                "GITHUB_REPOSITORY": "dono/repo",
                "GITHUB_TOKEN": "token",
                "GITHUB_EVENT_NAME": "issues",
                "GITHUB_EVENT_PATH": str(evento),
            }
            with mock.patch.object(
                cli.issue_status,
                "executar",
                side_effect=RuntimeError("label `[status:em execução]` não existe"),
            ):
                texto = _texto(
                    cli.issue_status_command,
                    evento=evento,
                    nome="issues",
                    dry_run=True,
                    ambiente=ambiente,
                )
        self.assertIn("label `[status:em execução]` não existe", texto)


class ProvaTests(unittest.TestCase):
    def test_arvore_em_repouso_escapa_o_problema(self):
        resultado = CheckResult("testes", False, "1 desvio", problems=["citação `[[test]]` errada"])
        texto = _prova_texto([(prova.testes, "run", lambda *_: resultado)])
        self.assertIn("citação `[[test]]` errada", texto)

    def test_rotulo_do_caso_escapa_o_texto(self):
        caso = prova.Perturbacao("a.md", "[rust] · plano · casos", 0, 0, "1", 1, 2)
        texto = _prova_texto(
            [
                (prova.testes, "run", lambda *_: CheckResult("testes", True, "ok")),
                (prova.testes, "medir", lambda *_: MEDIDA),
                (prova, "casos", lambda *_: [caso]),
                (prova, "_conferir", lambda *_: []),
                (prova, "_caso_novo", lambda *_: []),
            ]
        )
        self.assertIn("[rust] · plano · casos", texto)

    def test_falha_da_prova_escapa_o_texto(self):
        texto = _prova_texto(
            [
                (prova.testes, "run", lambda *_: CheckResult("testes", True, "ok")),
                (prova.testes, "medir", lambda *_: MEDIDA),
                (prova, "casos", lambda *_: []),
                (prova, "_caso_novo", lambda *_: ["caso novo: `tests/[x].py` reprovou"]),
            ]
        )
        self.assertIn("caso novo: `tests/[x].py` reprovou", texto)


if __name__ == "__main__":
    unittest.main()
