"""Testes de `config`: os caminhos derivados, a descoberta da raiz e o erro que vira exit 2.

`Settings` é a única porta de configuração do gate: todo verificador recebe caminhos dela, nunca de uma
string montada no meio do código. A árvore dos testes é temporária e nenhum toca o repositório real.
"""

from __future__ import annotations

import tempfile
import unittest
from pathlib import Path

from typer.testing import CliRunner

from wyd_ops.cli import app
from wyd_ops.config import Settings, descobrir_raiz


class ConfigTests(unittest.TestCase):
    def setUp(self) -> None:
        self.raiz = Path(self.enterContext(tempfile.TemporaryDirectory())).resolve()
        self.faltando = self.raiz / "nao-existe"

    def test_raiz_valida_deriva_todos_os_caminhos(self) -> None:
        settings = Settings.de(self.raiz)

        self.assertEqual(settings.root, self.raiz)
        esperado = {
            "planning": "planejamento-1.0.0",
            "docs": "wyd-docs",
            "content": "wyd-docs/docs",
            "staging": "wyd-docs/.build/docs",
            "site": "wyd-docs/site",
            "redirects": "wyd-docs/redirects.tsv",
            "tests": "wyd-ops/tests",
        }
        for propriedade, relativo in esperado.items():
            with self.subTest(propriedade=propriedade):
                self.assertEqual(getattr(settings, propriedade), self.raiz / relativo)

    def test_raiz_inexistente_falha_com_o_motivo(self) -> None:
        with self.assertRaises(ValueError) as erro:
            Settings.de(self.faltando)

        self.assertIn("raiz inexistente", str(erro.exception))

    def test_cli_traduz_a_raiz_inexistente_em_exit_2(self) -> None:
        resultado = CliRunner().invoke(app, ["gate", "fast", "--root", str(self.faltando)])

        self.assertEqual(resultado.exit_code, 2)

    def test_descobrir_raiz_sobe_ate_a_arvore_do_repositorio(self) -> None:
        for pasta in ("planejamento-1.0.0", "wyd-docs"):
            (self.raiz / pasta).mkdir()
        fundo = self.raiz / "wyd-ops" / "src"
        fundo.mkdir(parents=True)

        self.assertEqual(descobrir_raiz(fundo), self.raiz)

    def test_sem_as_duas_pastas_devolve_o_ponto_de_partida(self) -> None:
        # As duas pastas são obrigatórias: uma só não é raiz, e sem nenhuma o retorno é a partida.
        (self.raiz / "com-plano" / "planejamento-1.0.0").mkdir(parents=True)
        casos = {
            "meia árvore": self.raiz / "com-plano" / "fundo",
            "nenhuma pasta": self.raiz / "limpo" / "fundo",
        }
        for nome, fundo in casos.items():
            with self.subTest(caso=nome):
                fundo.mkdir(parents=True)
                self.assertEqual(descobrir_raiz(fundo), fundo)


if __name__ == "__main__":
    unittest.main()
