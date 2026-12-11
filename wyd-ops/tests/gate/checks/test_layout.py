"""Testes do domínio `layout` do gate.

Fixtures em `fixtures_layout.py`; a árvore temporária vem de `arvore._repo`.
"""

from __future__ import annotations

import unittest
from pathlib import PurePosixPath

from wyd_ops.gate.checks import (
    layout,
)


class LayoutTests(unittest.TestCase):
    def test_scripts_de_ci_so_em_wyd_ops(self):
        self.assertIsNotNone(layout.validar_caminho(PurePosixPath("scripts/ci/db-prepare.sh")))
        self.assertIsNone(layout.validar_caminho(PurePosixPath("wyd-ops/scripts/ci/db-prepare.sh")))

    def test_deny_so_em_wyd_ops(self):
        self.assertIsNotNone(layout.validar_caminho(PurePosixPath("deny.toml")))
        self.assertIsNone(layout.validar_caminho(PurePosixPath("wyd-ops/deny.toml")))

    def test_planejamento_nao_aceita_artefato_solto_nem_executavel(self):
        self.assertIsNotNone(
            layout.validar_caminho(PurePosixPath("planejamento-0.1.0/slice-wyd-db-001-wyd-net-001.md"))
        )
        self.assertIsNotNone(
            layout.validar_caminho(PurePosixPath("planejamento-0.1.0/wyd-db/scripts/schema.py"))
        )
        self.assertIsNone(layout.validar_caminho(PurePosixPath("planejamento-0.1.0/wyd-db/lacunas.md")))

    def test_gitkeep_so_em_pasta_reservada(self):
        self.assertIsNone(layout.validar_caminho(PurePosixPath("wyd-portal/src/auth/.gitkeep")))
        self.assertIsNone(layout.validar_caminho(PurePosixPath("wyd-client/tools/.gitkeep")))
        self.assertIsNotNone(layout.validar_caminho(PurePosixPath("crates/wyd-core/.gitkeep")))

    def test_config_do_portal_no_topo(self):
        self.assertIsNone(layout.validar_caminho(PurePosixPath("wyd-portal/tsconfig.json")))
        self.assertIsNone(layout.validar_caminho(PurePosixPath("wyd-portal/.env.example")))
        self.assertIsNone(layout.validar_caminho(PurePosixPath("wyd-portal/biome.json")))
        self.assertIsNone(layout.validar_caminho(PurePosixPath("wyd-portal/vitest.config.ts")))
        self.assertIsNone(layout.validar_caminho(PurePosixPath("wyd-portal/playwright.config.ts")))
        self.assertIsNone(layout.validar_caminho(PurePosixPath("wyd-portal/AGENTS.md")))

    def test_componentes_e_unidade_do_portal(self):
        # Componente compartilhado tem módulo próprio; pasta de teste tem nível.
        self.assertIsNone(layout.validar_caminho(PurePosixPath("wyd-portal/src/componentes/form.tsx")))
        self.assertIsNone(layout.validar_caminho(PurePosixPath("wyd-portal/tests/unidade/repo.test.ts")))
        self.assertIsNone(layout.validar_caminho(PurePosixPath("wyd-portal/tests/unidade/.gitkeep")))
        # Módulo inventado e nível de teste inventado continuam reprovando.
        self.assertIsNotNone(layout.validar_caminho(PurePosixPath("wyd-portal/src/qualquer/x.ts")))
        self.assertIsNotNone(layout.validar_caminho(PurePosixPath("wyd-portal/tests/unit/x.test.ts")))
        self.assertTrue(layout._ignorar(PurePosixPath("wyd-portal/next-env.d.ts")))
        self.assertTrue(layout._ignorar(PurePosixPath("wyd-portal/tsconfig.tsbuildinfo")))

    def test_dockerfile_so_em_wyd_ops(self):
        self.assertIsNone(layout.validar_caminho(PurePosixPath("wyd-ops/wyd-server.Dockerfile")))
        self.assertIsNotNone(layout.validar_caminho(PurePosixPath("wyd-server/Dockerfile")))
