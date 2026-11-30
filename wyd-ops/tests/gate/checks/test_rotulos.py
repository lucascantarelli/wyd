"""Testes do domínio `rotulos` do gate.

Fixtures em `fixtures_rotulos.py`; a árvore temporária vem de `arvore._repo`.
"""

from __future__ import annotations

import unittest

from wyd_ops.gate.checks import rotulos
from wyd_ops.gate.workspace import Workspace

from ..arvore import _repo
from ..fixtures_rotulos import (
    ROTULOS_AREAS,
    ROTULOS_COBERTOS,
    ROTULOS_CRATE_NOVO,
    ROTULOS_PASTA_NOVA,
    ROTULOS_PREFIXO_MORTO,
)


class RotuloTests(unittest.TestCase):
    def test_pasta_de_topo_coberta_passa(self) -> None:
        problemas = rotulos.verificar(Workspace(_repo(ROTULOS_COBERTOS)), ROTULOS_AREAS)

        self.assertEqual(problemas, [])

    def test_pasta_nova_sem_area_reprova(self) -> None:
        problemas = rotulos.verificar(Workspace(_repo(ROTULOS_PASTA_NOVA)), ROTULOS_AREAS)

        self.assertEqual(len(problemas), 1)
        self.assertIn("nova/", problemas[0])
        self.assertIn("area/*", problemas[0])

    def test_crate_novo_sem_area_reprova(self) -> None:
        problemas = rotulos.verificar(Workspace(_repo(ROTULOS_CRATE_NOVO)), ROTULOS_AREAS)

        self.assertEqual(len(problemas), 1)
        self.assertIn("crates/wyd-novo/", problemas[0])
        self.assertIn("area/*", problemas[0])

    def test_prefixo_sem_caminho_na_arvore_reprova(self) -> None:
        problemas = rotulos.verificar(Workspace(_repo(ROTULOS_PREFIXO_MORTO)), ROTULOS_AREAS)

        self.assertEqual(len(problemas), 1)
        self.assertIn("ops/", problemas[0])
        self.assertIn("sem caminho na árvore", problemas[0])


if __name__ == "__main__":
    unittest.main()
