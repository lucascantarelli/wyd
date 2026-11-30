"""Testes do domínio `censos` do gate.

Fixtures em `fixtures_censos.py`; a árvore temporária vem de `arvore._repo`.
"""

from __future__ import annotations

import unittest

from wyd_ops.gate.checks import (
    censos,
)
from wyd_ops.gate.workspace import Workspace

from ..arvore import _repo
from ..fixtures_censos import (
    CENSO_ATOS_CORRETO,
    CENSO_ATOS_DATA_NA_FRASE,
    CENSO_ATOS_DATADO,
    CENSO_ATOS_LEVA_12,
    CENSO_ATOS_LEVA_DISTANTE,
    CENSO_ATOS_NEGRITO_FRASE,
    CENSO_ATOS_TEXTO_CORRIDO,
    CENSO_ATOS_TEXTO_CORRIDO_DATADO,
    CENSO_ATOS_TOTAL_DOZE,
    CENSO_ATOS_VELHO,
    CENSO_ATOS_VELHO_ABAIXO_METADE,
    CENSO_OK,
)


class CensoTests(unittest.TestCase):
    def test_mede_atos_celulas_e_qblk(self):
        root = _repo(CENSO_OK)
        medida = censos.medidas(Workspace(root))
        self.assertEqual(medida.atos["total"], 2)
        self.assertEqual((medida.teste, medida.issue), (1, 1))
        self.assertEqual(medida.qblk, ["Q-BLK-01"])

    def test_atos_sem_de_aceite_reprova(self):
        resultado = censos.run(Workspace(_repo(CENSO_ATOS_VELHO)))
        self.assertFalse(resultado.ok)
        self.assertTrue(any("cita 3 atos" in problema for problema in resultado.problems), resultado.problems)

    def test_atos_sem_de_aceite_correto_passa(self):
        resultado = censos.run(Workspace(_repo(CENSO_ATOS_CORRETO)))
        self.assertTrue(resultado.ok, resultado.problems)

    def test_citacao_velha_abaixo_da_metade_do_total_reprova(self):
        resultado = censos.run(Workspace(_repo(CENSO_ATOS_VELHO_ABAIXO_METADE)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("cita 2 atos, medido 5" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_contagem_de_leva_fica_fora_do_censo(self):
        resultado = censos.run(Workspace(_repo(CENSO_ATOS_LEVA_12)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertTrue(
            any("12 atos" in detalhe and "contagem de leva" in detalhe for detalhe in resultado.details),
            resultado.details,
        )

    def test_texto_corrido_reprova(self):
        resultado = censos.run(Workspace(_repo(CENSO_ATOS_TEXTO_CORRIDO)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("cita 3 atos, medido 2" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_negrito_cobrindo_numero_e_palavra_reprova(self):
        resultado = censos.run(Workspace(_repo(CENSO_ATOS_NEGRITO_FRASE)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("cita 3 atos, medido 2" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_texto_corrido_datado_passa(self):
        resultado = censos.run(Workspace(_repo(CENSO_ATOS_TEXTO_CORRIDO_DATADO)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertTrue(
            any("2026-11-24" in detalhe and "3 atos" in detalhe for detalhe in resultado.details),
            resultado.details,
        )

    def test_leva_em_outra_oracao_nao_isenta_o_total(self):
        resultado = censos.run(Workspace(_repo(CENSO_ATOS_LEVA_DISTANTE)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("cita 12 atos, medido 2" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_citacao_total_de_12_reprova(self):
        resultado = censos.run(Workspace(_repo(CENSO_ATOS_TOTAL_DOZE)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("cita 12 atos, medido 2" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_atos_em_secao_datada_nao_reprova(self):
        resultado = censos.run(Workspace(_repo(CENSO_ATOS_DATADO)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertTrue(
            any("seção datada 2026-11-24" in detalhe for detalhe in resultado.details),
            resultado.details,
        )

    def test_atos_com_data_na_frase_nao_reprova(self):
        resultado = censos.run(Workspace(_repo(CENSO_ATOS_DATA_NA_FRASE)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertTrue(
            any("data 2026-11-24 na frase" in detalhe for detalhe in resultado.details),
            resultado.details,
        )
