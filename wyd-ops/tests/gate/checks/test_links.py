"""Testes do domínio `links` do gate.

Fixtures em `fixtures_links.py`; a árvore temporária vem de `arvore._repo`.
"""

from __future__ import annotations

import unittest

from wyd_ops.gate.checks import (
    links,
)
from wyd_ops.gate.workspace import Workspace

from ..arvore import _repo
from ..fixtures_links import (
    SINTAXE_1X_CITADA,
    SINTAXE_1X_USADA,
    SITE_DIRETORIO,
    SITE_OK,
    SITE_QUEBRADO,
    SITE_RELATIVO,
)


class LinkTests(unittest.TestCase):
    def _rodar(self, dados: dict[str, str]):
        root = _repo(dados)
        site = root / "site"
        site.mkdir(exist_ok=True)
        for nome, conteudo in dados.items():
            destino = site / nome
            destino.parent.mkdir(parents=True, exist_ok=True)
            destino.write_text(conteudo, encoding="utf-8")
        redirects = root / "wyd-docs/redirects.tsv"
        redirects.parent.mkdir(parents=True, exist_ok=True)
        redirects.write_text("", encoding="utf-8")
        return links.run(Workspace(root), site)

    def test_link_interno_existente_passa(self):
        resultado = self._rodar(SITE_OK)
        self.assertTrue(resultado.ok, resultado.problems)

    def test_link_interno_quebrado_falha(self):
        resultado = self._rodar(SITE_QUEBRADO)
        self.assertFalse(resultado.ok)
        self.assertTrue(any("falta.html" in p for p in resultado.problems))

    def test_link_para_diretorio_resolve_index(self):
        resultado = self._rodar(SITE_DIRETORIO)
        self.assertTrue(resultado.ok, resultado.problems)

    def test_link_com_pai_e_normalizado(self):
        resultado = self._rodar(SITE_RELATIVO)
        self.assertTrue(resultado.ok, resultado.problems)

    def test_diretorio_sem_index_falha(self):
        dados = dict(SITE_DIRETORIO)
        dados.pop("pasta/index.html")
        resultado = self._rodar(dados)
        self.assertFalse(resultado.ok)
        self.assertTrue(any("pasta" in p for p in resultado.problems))


class SintaxeTests(unittest.TestCase):
    def _rodar(self, dados: dict[str, str]):
        root = _repo(dados)
        links._WS = Workspace(root)
        return links._checar_sintaxe(root / "wyd-docs/docs")

    def test_sintaxe_citada_em_code_span_passa(self):
        problemas, arquivos = self._rodar(SINTAXE_1X_CITADA)
        self.assertEqual((problemas, arquivos), ([], 1))

    def test_sintaxe_fora_de_code_span_reprova(self):
        problemas, _ = self._rodar(SINTAXE_1X_USADA)
        self.assertTrue(any("sintaxe MkDocs 1.x (admonition)" in p for p in problemas))
