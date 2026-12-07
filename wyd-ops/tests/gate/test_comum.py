"""Testes do domínio `comum` do gate.

Fixtures em `fixtures_comum.py`; a árvore temporária vem de `arvore._repo`.
"""

from __future__ import annotations

import json
import multiprocessing
import subprocess
import sys
import unittest
from pathlib import Path
from unittest import mock

from wyd_ops.gate.checks import (
    links,
)
from wyd_ops.gate.workspace import Workspace

from .arvore import _repo
from .fixtures_lacunas import (
    LACUNA_OK,
)
from .fixtures_links import (
    SITE_OK,
    site_com_falhas,
    site_repetido,
)
from .fixtures_skills import (
    SKILLS_OK,
)


class WorkspaceTests(unittest.TestCase):
    def test_indice_e_cache_compartilham_a_mesma_leitura(self):
        root = _repo(LACUNA_OK)
        ws = Workspace(root)
        caminho = root / "planejamento-0.1.0/wyd-teste/evidencia.md"
        self.assertIs(ws.read(caminho), ws.read(caminho))
        self.assertEqual(ws.find("planejamento-0.1.0/wyd-teste/evidencia.md"), caminho)
        self.assertEqual(ws.find("evidencia.md"), caminho)


class ParaleloTests(unittest.TestCase):
    @unittest.skipIf(
        sys.platform == "win32",
        "skip apenas do Windows: não há fork; Linux e macOS provam o caminho paralelo",
    )
    def test_paralelo_e_sequencial_iguais_em_falhas(self):
        """Linux e macOS (fork) executam os dois caminhos; só o Windows é skip.

        O teste é deliberadamente sensível à ordem: não ordena nem normaliza a lista
        antes de comparar. O volume de 32 páginas garante que `_analisar_todas` use
        processos em vez de cair no caminho sequencial. No Linux e no macOS, a ausência
        de `fork` reprova em vez de pular, para o gate não ficar verde sem provar o
        caminho.
        """
        self.assertIn(
            "fork",
            multiprocessing.get_all_start_methods(),
            "o gate Linux/macOS exige fork para provar o caminho paralelo",
        )
        dados = site_com_falhas(32)
        root = _repo({"wyd-docs/redirects.tsv": ""})
        site = root / "site"
        for nome, conteudo in dados.items():
            (site / nome).parent.mkdir(parents=True, exist_ok=True)
            (site / nome).write_text(conteudo, encoding="utf-8")

        ws = Workspace(root)
        original = links._analisar_todas

        def sequencial(paginas, trabalhadores=None):
            return original(paginas, trabalhadores=1)

        def paralelo(paginas, trabalhadores=None):
            return original(paginas, trabalhadores=4)

        with mock.patch.object(links, "_analisar_todas", sequencial):
            esperado = links.run(ws, site)
        with mock.patch.object(links, "_analisar_todas", paralelo):
            obtido = links.run(ws, site)

        self.assertFalse(esperado.ok)
        self.assertEqual(obtido.ok, esperado.ok)
        self.assertEqual(len(esperado.problems), 32 * 3)
        self.assertEqual(obtido.problems, esperado.problems)

    def test_exportar_importar_preserva_coletor(self):
        root = _repo({})
        caminho = root / "pagina.html"
        caminho.write_text(SITE_OK["index.html"], encoding="utf-8")
        links._WS = Workspace(root)
        original = links._analisar(caminho)
        copia = links.Coletor.importar(original.exportar())
        self.assertEqual(copia.exportar(), original.exportar())

    def test_cli_processa_site_grande_e_mantem_resumo(self):
        dados = site_repetido(36)
        root = _repo({"wyd-docs/redirects.tsv": ""})
        site = root / "site"
        for nome, conteudo in dados.items():
            (site / nome).parent.mkdir(parents=True, exist_ok=True)
            (site / nome).write_text(conteudo, encoding="utf-8")
        processo = subprocess.run(
            [
                sys.executable,
                "-m",
                "wyd_ops",
                "gate",
                "check",
                "links",
                "--root",
                str(root),
                "--site",
                str(site),
                "--json",
            ],
            cwd=Path(__file__).resolve().parents[1],
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(processo.returncode, 0, processo.stderr)
        payload = json.loads(processo.stdout)
        self.assertEqual(payload["domains"][0]["summary"], "36 páginas, 0 fontes")


class CliTests(unittest.TestCase):
    def test_check_json_devolve_contrato_legivel(self):
        root = _repo(SKILLS_OK)
        processo = subprocess.run(
            [
                sys.executable,
                "-m",
                "wyd_ops",
                "gate",
                "check",
                "skills",
                "--root",
                str(root),
                "--json",
            ],
            cwd=Path(__file__).resolve().parents[1],
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(processo.returncode, 0, processo.stderr)
        payload = json.loads(processo.stdout)
        self.assertTrue(payload["ok"])
        self.assertEqual(payload["domains"][0]["domain"], "skills")
        self.assertIn("duration_ms", payload["domains"][0])
