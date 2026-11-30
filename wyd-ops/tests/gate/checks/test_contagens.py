"""Testes do domínio `contagens` do gate.

Fixtures em `fixtures_contagens.py`; a árvore temporária vem de `arvore._repo`.
"""

from __future__ import annotations

import unittest

from wyd_ops.gate.checks import (
    contagens,
)
from wyd_ops.gate.workspace import Workspace

from ..arvore import _repo
from ..fixtures_contagens import (
    CONTAGEM_OK,
    REQUISITOS_TABELA_DIVERGENTE,
    REQUISITOS_TABELA_OK,
)


class ContagemTests(unittest.TestCase):
    def test_medidas_da_serie_coincidem(self):
        root = _repo(CONTAGEM_OK)
        medida = contagens.medidas(Workspace(root))
        self.assertEqual((medida.arquivos, medida.tabelas), (1, 2))
        self.assertEqual(contagens.medir_ddl(root), 1)
        self.assertEqual(contagens.medir_plano(root), 1)

    def test_citacao_de_censo_com_unidade_antiga_fontes_reprova(self):
        for linha in (
            "> **Estado:** V · gate verde; 271 páginas / 512 fontes.\n",
            "> **Estado:** V · gate verde; o censo das 512 fontes segue em §9.1.\n",
        ):
            dados = dict(CONTAGEM_OK)
            dados["planejamento-1.0.0/status-planejamento.md"] = linha
            root = _repo(dados)
            contagens._WS = Workspace(root)
            problemas, _ = contagens._checar_arquivo(
                root, "planejamento-1.0.0/status-planejamento.md", None, 512, 271, 269, 243
            )
            self.assertTrue(any("unidade antiga" in p for p in problemas), (linha, problemas))


class RequisitosTabelaTests(unittest.TestCase):
    def test_contagem_de_rf_rnf_confere_com_as_specs(self):
        root = _repo(REQUISITOS_TABELA_OK)
        contagens._WS = Workspace(root)
        problemas, ok = contagens._checar_requisitos_tabela(root)
        self.assertEqual(problemas, [])
        self.assertTrue(any("wyd-db 1 RF" in item for item in ok))

    def test_contagem_de_rf_divergente_reprova(self):
        root = _repo(REQUISITOS_TABELA_DIVERGENTE)
        contagens._WS = Workspace(root)
        problemas, _ = contagens._checar_requisitos_tabela(root)
        self.assertTrue(
            any("cita 2 RF" in problema and "1 IDs únicos" in problema for problema in problemas),
            problemas,
        )
