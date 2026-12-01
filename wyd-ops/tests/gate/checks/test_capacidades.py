"""Testes do domínio `capacidades` do gate.

Fixtures em `fixtures_capacidades.py`; a árvore temporária vem de `arvore._repo`.
"""

from __future__ import annotations

import unittest

from wyd_ops.gate.checks import (
    capacidades,
)
from wyd_ops.gate.workspace import Workspace

from ..arvore import _repo
from ..fixtures_capacidades import (
    CAPACIDADES_DATA_NA_LINHA,
    CAPACIDADES_DATA_NAO_QUALIFICA,
    CAPACIDADES_HISTORICO,
    CAPACIDADES_MEDIDA_NOVA,
    CAPACIDADES_OK,
    CAPACIDADES_PLANEJADO,
    CAPACIDADES_RECORTE,
    CAPACIDADES_RECORTE_CAP,
    CAPACIDADES_SECAO_HERDADA,
    CAPACIDADES_SEM_DONO,
    CAPACIDADES_SEM_EXECUCAO_VELHO,
    CAPACIDADES_TOTAL_OK,
    CAPACIDADES_TOTAL_VELHO,
    CAPACIDADES_VELHO,
)


class CapacidadeTests(unittest.TestCase):
    def test_citacao_de_acordo_com_o_censo(self):
        resultado = capacidades.run(Workspace(_repo(CAPACIDADES_OK)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("2 citação(ões)", resultado.summary)
        self.assertIn("20 cobertas", resultado.summary)

    def test_numero_velho_reprova_com_arquivo_e_linha(self):
        resultado = capacidades.run(Workspace(_repo(CAPACIDADES_VELHO)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("pagina.md:3" in problema and "cita 14" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_secao_datada_antes_da_medicao_fica_fora(self):
        resultado = capacidades.run(Workspace(_repo(CAPACIDADES_HISTORICO)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("1 histórica(s)/planejada(s)", resultado.summary)
        self.assertIn("— isenta: seção datada herdada (2026-11-24)", resultado.details[0])
        self.assertNotIn("registro histórico", resultado.details[0])

    def test_meta_de_cobertura_fica_fora(self):
        resultado = capacidades.run(Workspace(_repo(CAPACIDADES_PLANEJADO)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("— isenta: transição/planejado (`vai de`)", resultado.details[0])
        self.assertNotIn("data na frase", resultado.details[0])
        self.assertIn("1 histórica(s)/planejada(s)", resultado.summary)

    def test_le_o_censo_do_dono_em_vez_de_fixar_vinte(self):
        resultado = capacidades.run(Workspace(_repo(CAPACIDADES_MEDIDA_NOVA)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("21 cobertas", resultado.summary)

    def test_dono_ausente_nao_inventa_medida(self):
        with self.assertRaises(capacidades.Erro):
            capacidades.run(Workspace(_repo(CAPACIDADES_SEM_DONO)))

    def test_total_de_capacidades_sem_de_39(self):
        resultado = capacidades.run(Workspace(_repo(CAPACIDADES_TOTAL_OK)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("1 citação(ões)", resultado.summary)

    def test_total_velho_de_capacidades_reprova(self):
        resultado = capacidades.run(Workspace(_repo(CAPACIDADES_TOTAL_VELHO)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("cita 38" in problema and "mede 39" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_sem_execucao_fora_da_forma_longa_reprova(self):
        resultado = capacidades.run(Workspace(_repo(CAPACIDADES_SEM_EXECUCAO_VELHO)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("cita 18" in problema and "mede 19" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_recorte_de_cap_nn_nao_conta_como_censo(self):
        resultado = capacidades.run(Workspace(_repo(CAPACIDADES_RECORTE)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("0 citação(ões)", resultado.summary)

    def test_subsecao_herda_a_data_do_cabecalho_pai(self):
        resultado = capacidades.run(Workspace(_repo(CAPACIDADES_SECAO_HERDADA)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("— isenta: seção datada herdada (2026-11-24)", resultado.details[0])
        self.assertNotIn("registro histórico", resultado.details[0])
        self.assertIn("1 histórica(s)/planejada(s)", resultado.summary)

    def test_recorte_com_cap_nn_ou_que_nao_conta(self):
        resultado = capacidades.run(Workspace(_repo(CAPACIDADES_RECORTE_CAP)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("0 citação(ões)", resultado.summary)

    def test_data_na_frase_isenta_e_explica(self):
        resultado = capacidades.run(Workspace(_repo(CAPACIDADES_DATA_NA_LINHA)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("— isenta: data na frase (2026-11-24)", resultado.details[0])
        self.assertNotIn("seção datada", resultado.details[0])
        self.assertIn("1 histórica(s)/planejada(s)", resultado.summary)

    def test_data_em_outra_frase_nao_isenta_numero_velho(self):
        resultado = capacidades.run(Workspace(_repo(CAPACIDADES_DATA_NAO_QUALIFICA)))
        self.assertFalse(resultado.ok)
        self.assertEqual(1, len(resultado.problems), resultado.problems)
        self.assertTrue(any("cita 38" in problema for problema in resultado.problems), resultado.problems)
        self.assertFalse(any("cita 23" in problema for problema in resultado.problems), resultado.problems)
