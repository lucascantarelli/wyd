"""Testes do domínio `caminhos` do gate.

Fixtures em `fixtures_caminhos.py`; a árvore temporária vem de `arvore._repo`.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import unittest
from pathlib import Path

from wyd_ops.gate.checks import (
    caminhos,
)
from wyd_ops.gate.workspace import Workspace

from ..arvore import _repo
from ..fixtures_caminhos import (
    CAMINHOS_DATA_FRASE,
    CAMINHOS_DECLARADO,
    CAMINHOS_IGNORADO,
    CAMINHOS_ISENTO,
    CAMINHOS_MORTO,
    CAMINHOS_OK,
)


class CaminhoTests(unittest.TestCase):
    def test_as_quatro_raizes_resolvem(self):
        resultado = caminhos.run(Workspace(_repo(CAMINHOS_OK)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("5 citação(ões) de caminho conferida(s)", resultado.summary)
        self.assertIn("5 resolvida(s)", resultado.summary)

    def test_crates_planejado_nao_isenta_por_prefixo(self):
        resultado = caminhos.run(Workspace(_repo(CAMINHOS_MORTO)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any(
                "pagina.md:3" in problema and "crates/wyd-teste/src/migrate.rs" in problema
                for problema in resultado.problems
            ),
            resultado.problems,
        )

    def test_placeholder_pasta_outro_caminho_e_arvore_ignorada_nao_entram(self):
        resultado = caminhos.run(Workspace(_repo(CAMINHOS_IGNORADO)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("0 citação(ões) de caminho conferida(s)", resultado.summary)

    def test_cada_marca_de_ausencia_isenta_com_o_motivo(self):
        resultado = caminhos.run(Workspace(_repo(CAMINHOS_DECLARADO)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("3 declarada(s)", resultado.summary)
        # O detalhe imprime o trecho que casou no regex, não a palavra flexionada.
        for marca in ("planejad", "ausente", "não existe"):
            self.assertTrue(
                any(f"(`{marca}`)" in detalhe for detalhe in resultado.details),
                (marca, resultado.details),
            )

    def test_data_na_propria_frase_isenta_com_a_data(self):
        resultado = caminhos.run(Workspace(_repo(CAMINHOS_DATA_FRASE)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("1 isenta(s) por data", resultado.summary)
        self.assertIn("data na frase (2026-11-20)", resultado.details[0])

    def _cli(self, root, aviso: bool):
        ambiente = {**os.environ, "WYD_OPS_JOBS": "1"}
        if aviso:
            ambiente["WYD_GATE_AVISO"] = "caminhos"
        return subprocess.run(
            [
                sys.executable,
                "-m",
                "wyd_ops",
                "gate",
                "check",
                "caminhos",
                "--root",
                str(root),
                "--json",
            ],
            cwd=Path(__file__).resolve().parents[1],
            capture_output=True,
            text=True,
            check=False,
            env=ambiente,
        )

    def test_modo_aviso_reporta_o_problema_sem_derrubar_o_gate(self):
        processo = self._cli(_repo(CAMINHOS_MORTO), aviso=True)
        self.assertEqual(processo.returncode, 0, processo.stdout + processo.stderr)
        dominio = json.loads(processo.stdout)["domains"][0]
        self.assertTrue(dominio["aviso"])
        self.assertTrue(dominio["problems"])
        self.assertIn("migrate.rs", dominio["problems"][0])

    def test_sem_aviso_o_gate_reprova(self):
        processo = self._cli(_repo(CAMINHOS_MORTO), aviso=False)
        self.assertEqual(processo.returncode, 1, processo.stdout + processo.stderr)

    def test_ausencia_declarada_e_secao_datada_isentam_com_rastro(self):
        resultado = caminhos.run(Workspace(_repo(CAMINHOS_ISENTO)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("1 declarada(s) ausente(s)/planejada(s)", resultado.summary)
        self.assertIn("1 isenta(s) por data", resultado.summary)
        self.assertTrue(
            any("futuro.rs" in detalhe and "ausência declarada" in detalhe for detalhe in resultado.details),
            resultado.details,
        )
        self.assertTrue(
            any(
                "retirado.rs" in detalhe and "seção datada 2026-11-24" in detalhe
                for detalhe in resultado.details
            ),
            resultado.details,
        )
