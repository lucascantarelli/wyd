"""Testes do domínio `hoje` do gate.

Fixtures em `fixtures_hoje.py`; a árvore temporária vem de `arvore._repo`.
"""

from __future__ import annotations

import unittest

from wyd_ops.gate.checks import (
    hoje,
)
from wyd_ops.gate.workspace import Workspace

from ..arvore import _repo
from ..fixtures_hoje import (
    HOJE_ATOS_OK,
    HOJE_ATOS_VELHO,
    HOJE_CAPACIDADES_VELHO,
    HOJE_CONTAGENS_AMBIGUO,
    HOJE_CONTAGENS_FONTES,
    HOJE_CONTAGENS_MATERIALIZADA,
    HOJE_CONTAGENS_OUTRO_CONJUNTO,
    HOJE_CONTAGENS_SITE,
    HOJE_CONTAGENS_VELHO,
    HOJE_CONTEXTO_AMBIGUO,
    HOJE_CONTEXTO_DONO,
    HOJE_CONTEXTO_OK,
    HOJE_CONTEXTO_UNIDADE,
    HOJE_SECAO_DATADA,
    HOJE_SEM_UNIDADE,
)


class HojeTests(unittest.TestCase):
    def test_atos_de_hoje_divergente_reprova(self):
        resultado = hoje.run(Workspace(_repo(HOJE_ATOS_VELHO)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("hoje 3 atos" in problema and "mede 2 atos" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_atos_de_hoje_correto_passa(self):
        resultado = hoje.run(Workspace(_repo(HOJE_ATOS_OK)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("1 citação(ões) de `hoje` conferida(s)", resultado.summary)

    def test_secao_datada_isenta_com_rastro(self):
        resultado = hoje.run(Workspace(_repo(HOJE_SECAO_DATADA)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertTrue(
            any("seção datada 2026-11-24" in detalhe for detalhe in resultado.details),
            resultado.details,
        )

    def test_capacidades_de_hoje_divergente_reprova(self):
        resultado = hoje.run(Workspace(_repo(HOJE_CAPACIDADES_VELHO)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("hoje 14 de 39 capacidades" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_numero_sem_unidade_fica_fora(self):
        resultado = hoje.run(Workspace(_repo(HOJE_SEM_UNIDADE)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("0 citação(ões) de `hoje` conferida(s)", resultado.summary)

    def test_numero_sem_unidade_atribuido_pelo_dono_reprova(self):
        resultado = hoje.run(Workspace(_repo(HOJE_CONTEXTO_DONO)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("hoje 3 atos" in problema and "mede 2 atos" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_numero_sem_unidade_atribuido_pela_unidade_reprova(self):
        resultado = hoje.run(Workspace(_repo(HOJE_CONTEXTO_UNIDADE)))
        self.assertFalse(resultado.ok)
        self.assertTrue(any("hoje 3 atos" in problema for problema in resultado.problems), resultado.problems)

    def test_atribuicao_por_contexto_sai_em_details(self):
        resultado = hoje.run(Workspace(_repo(HOJE_CONTEXTO_OK)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("1 por contexto", resultado.summary)
        self.assertTrue(
            any("contexto: unidade na cláusula" in detalhe for detalhe in resultado.details),
            resultado.details,
        )

    def test_razao_de_outra_medida_fica_fora(self):
        resultado = hoje.run(Workspace(_repo(HOJE_CONTEXTO_AMBIGUO)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("0 citação(ões) de `hoje` conferida(s)", resultado.summary)

    def test_contagens_de_hoje_divergente_reprova(self):
        resultado = hoje.run(Workspace(_repo(HOJE_CONTAGENS_VELHO)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any(
                "hoje 3 arquivos" in problema and "mede 2 arquivos" in problema
                for problema in resultado.problems
            ),
            resultado.problems,
        )
        self.assertFalse(any("9 tabelas" in problema for problema in resultado.problems))

    def test_fontes_de_hoje_exigem_censo_na_clausula(self):
        resultado = hoje.run(Workspace(_repo(HOJE_CONTAGENS_FONTES)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("diz `hoje 999 fontes`" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_paginas_do_site_de_hoje_reprovam(self):
        resultado = hoje.run(Workspace(_repo(HOJE_CONTAGENS_SITE)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("diz `hoje 999 páginas do site`" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_serie_materializada_fica_fora_da_checklist(self):
        resultado = hoje.run(Workspace(_repo(HOJE_CONTAGENS_MATERIALIZADA)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("0 citação(ões) de `hoje` conferida(s)", resultado.summary)

    def test_unidade_generica_com_outra_contagem_vizinha_fica_fora(self):
        resultado = hoje.run(Workspace(_repo(HOJE_CONTAGENS_AMBIGUO)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("0 citação(ões) de `hoje` conferida(s)", resultado.summary)

    def test_tabelas_de_outro_conjunto_ficam_fora(self):
        resultado = hoje.run(Workspace(_repo(HOJE_CONTAGENS_OUTRO_CONJUNTO)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("0 citação(ões) de `hoje` conferida(s)", resultado.summary)
