"""A saída legível do CLI trata o texto medido como texto, nunca como markup.

Rich interpreta `[nome]` como tag: sem `escape`, o texto vindo de arquivo, repositório ou GitHub
chegava ao terminal como markup interpretado e a chave sumia. O teste serializa a saída num
`Console` sem terminal e compara o texto.

Cada caso abaixo cobre um `erros.print`/`saida.print` que interpola texto do PR, das labels e da
issue.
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


if __name__ == "__main__":
    unittest.main()
