"""Testes do domínio `skills` do gate.

Fixtures em `fixtures_skills.py`; a árvore temporária vem de `arvore._repo`.
"""

from __future__ import annotations

import unittest

from wyd_ops.gate.checks import (
    skills,
)
from wyd_ops.gate.workspace import Workspace

from ..arvore import _repo
from ..fixtures_skills import (
    SKILLS_FORMULARIO_DIVERGENTE,
    SKILLS_OK,
    SKILLS_REPETE_FASE,
)


class SkillTests(unittest.TestCase):
    def test_roadmap_cita_skills_sem_repetir_fase(self):
        resultado = skills.run(Workspace(_repo(SKILLS_OK)))
        self.assertTrue(resultado.ok, resultado.problems)

    def test_roadmap_que_repete_fase_falha(self):
        resultado = skills.run(Workspace(_repo(SKILLS_REPETE_FASE)))
        self.assertFalse(resultado.ok)
        self.assertTrue(any("Fase" in p for p in resultado.problems))

    def test_formulario_fora_da_lista_fechada_falha(self):
        resultado = skills.run(Workspace(_repo(SKILLS_FORMULARIO_DIVERGENTE)))
        self.assertFalse(resultado.ok)
        self.assertTrue(any("skill-inventada" in p for p in resultado.problems))
        self.assertTrue(any("auditar-planejamento" in p for p in resultado.problems))
