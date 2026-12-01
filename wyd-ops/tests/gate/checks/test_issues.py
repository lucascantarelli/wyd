"""Testes do domínio `issues` do gate.

Fixtures em `fixtures_issues.py`; a árvore temporária vem de `arvore._repo`.
"""

from __future__ import annotations

import unittest

from wyd_ops.gate.checks import issues
from wyd_ops.gate.workspace import Workspace

from ..arvore import _repo
from ..fixtures_issues import (
    INVENTARIO,
    INVENTARIO_DASHBOARD_DIVERGENTE,
    INVENTARIO_DECLARA_SEM_CONTAGEM,
    INVENTARIO_SEM_PUBLICACAO,
    INVENTARIO_STATUS_DIVERGENTE,
)


class InventarioTests(unittest.TestCase):
    def test_inventario_de_paginas_soma_sistemas_e_status(self):
        resultado = issues.run(Workspace(_repo(INVENTARIO)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("60 páginas de issue em 4 sistemas", resultado.summary)
        self.assertIn("10 fatias, 40 WYDDB e 10 ADM", resultado.summary)

    def test_dashboard_com_paginas_divergentes_reprova(self):
        resultado = issues.run(Workspace(_repo(INVENTARIO_DASHBOARD_DIVERGENTE)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any(
                "cita 41 issues/fatias de wyd-db" in p and "inventário §7 mede 40" in p
                for p in resultado.problems
            ),
            resultado.problems,
        )

    def test_status_com_paginas_divergentes_reprova(self):
        resultado = issues.run(Workspace(_repo(INVENTARIO_STATUS_DIVERGENTE)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("cita 61 páginas de issue" in p and "inventário §7 soma 60" in p for p in resultado.problems),
            resultado.problems,
        )

    def test_sistema_sem_contagem_publicada_reprova(self):
        resultado = issues.run(Workspace(_repo(INVENTARIO_SEM_PUBLICACAO)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("wyd-client não publica a contagem" in p for p in resultado.problems),
            resultado.problems,
        )

    def test_declaracao_explicita_de_nao_publicar_contagem_passa(self):
        resultado = issues.run(Workspace(_repo(INVENTARIO_DECLARA_SEM_CONTAGEM)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertTrue(any("declara que não publica contagem" in linha for linha in resultado.details))


if __name__ == "__main__":
    unittest.main()
