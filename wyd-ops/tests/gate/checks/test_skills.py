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

    def test_referencia_a_skill_renomeada_falha(self):
        fixture = dict(SKILLS_OK)
        fixture[".agents/prompts/revisao.md"] = "Carregue `planejar-sistema-antigo` antes do diff.\n"
        resultado = skills.run(Workspace(_repo(fixture)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("planejar-sistema-antigo" in p and "não existe" in p for p in resultado.problems),
            resultado.problems,
        )

    def test_referencia_aposentada_mapeada_resolve(self):
        fixture = dict(SKILLS_OK)
        fixture[".agents/skills/aposentadas.md"] = (
            '{"versao": 1, "aposentadas": [{"nome": "planejar-sistema-antigo", '
            '"atual": "planejar-sistema", '
            '"evidencia": "planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md"}]}'
        )
        fixture[".agents/prompts/revisao.md"] = "A skill antiga `planejar-sistema-antigo` virou a atual.\n"
        resultado = skills.run(Workspace(_repo(fixture)))
        self.assertTrue(resultado.ok, resultado.problems)

    def test_aposentada_para_skill_inexistente_falha(self):
        fixture = dict(SKILLS_OK)
        fixture[".agents/skills/aposentadas.md"] = (
            '{"versao": 1, "aposentadas": [{"nome": "planejar-sistema-antigo", '
            '"atual": "planejar-sumiu", '
            '"evidencia": "planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md"}]}'
        )
        fixture[".agents/prompts/revisao.md"] = "A skill antiga `planejar-sistema-antigo` virou a atual.\n"
        resultado = skills.run(Workspace(_repo(fixture)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("planejar-sumiu" in p and "não existe" in p for p in resultado.problems),
            resultado.problems,
        )

    def test_marcador_historico_nao_isenta(self):
        fixture = dict(SKILLS_OK)
        fixture[".agents/prompts/revisao.md"] = (
            "<!-- skill-refs: historico -->\n"
            "A skill antiga `planejar-sistema-sumiu` virou a atual.\n"
            "<!-- /skill-refs -->\n"
        )
        resultado = skills.run(Workspace(_repo(fixture)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("planejar-sistema-sumiu" in p and "não existe" in p for p in resultado.problems),
            resultado.problems,
        )

    def test_formulario_fora_da_lista_fechada_falha(self):
        resultado = skills.run(Workspace(_repo(SKILLS_FORMULARIO_DIVERGENTE)))
        self.assertFalse(resultado.ok)
        self.assertTrue(any("skill-inventada" in p for p in resultado.problems))
        self.assertTrue(any("auditar-planejamento" in p for p in resultado.problems))

    def test_pr_template_sem_campo_de_memoria_falha(self):
        fixture = dict(SKILLS_OK)
        fixture[".github/pull_request_template.md"] = (
            "## Skills carregadas (e MCP/integrações)\n\n"
            "- **Skill obrigatória da issue:**\n"
            "- **Complementares usadas:**\n"
            "- **MCP usado:**\n"
            "- **Integrações usadas:**\n"
            "- **Como foi verificado:**\n"
        )
        resultado = skills.run(Workspace(_repo(fixture)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("Memória lida/gravada" in p for p in resultado.problems),
            resultado.problems,
        )

    def test_pr_template_ausente_falha(self):
        fixture = dict(SKILLS_OK)
        del fixture[".github/pull_request_template.md"]
        resultado = skills.run(Workspace(_repo(fixture)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("template de PR não existe" in p for p in resultado.problems),
            resultado.problems,
        )
