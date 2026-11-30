"""Testes do domínio `lacunas` do gate.

Fixtures em `fixtures_lacunas.py`; a árvore temporária vem de `arvore._repo`.
"""

from __future__ import annotations

import unittest

from wyd_ops.gate.checks import lacunas
from wyd_ops.gate.workspace import Workspace

from ..arvore import _repo
from ..fixtures_lacunas import (
    LACUNA_CITACAO_HISTORICA,
    LACUNA_CITACAO_MOTIVOS,
    LACUNA_CITACAO_OK,
    LACUNA_CITACAO_VELHA,
    LACUNA_OK,
    LACUNA_SEM_EVIDENCIA,
    OPS_LEDGER_DASHBOARD_DIVERGENTE,
    OPS_LEDGER_PROPRIO_OK,
    OPS_LEDGER_STATUS_APROVADA,
    OPS_LEDGER_STATUS_NAO_FECHADA,
)


class LacunaTests(unittest.TestCase):
    def test_fechada_com_evidencia_passa(self):
        resultado = lacunas.run(Workspace(_repo(LACUNA_OK)))
        self.assertTrue(resultado.ok, resultado.problems)

    def test_fechada_sem_evidencia_falha(self):
        resultado = lacunas.run(Workspace(_repo(LACUNA_SEM_EVIDENCIA)))
        self.assertFalse(resultado.ok)
        self.assertTrue(resultado.problems)

    def test_citacao_de_lacunas_do_wyd_db_passa(self):
        resultado = lacunas.run(Workspace(_repo(LACUNA_CITACAO_OK)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("3 citação(ões)", resultado.summary)

    def test_citacao_de_lacunas_velha_reprova(self):
        resultado = lacunas.run(Workspace(_repo(LACUNA_CITACAO_VELHA)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("cita 35 fechadas" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_citacao_de_lacunas_em_secao_datada_nao_reprova(self):
        resultado = lacunas.run(Workspace(_repo(LACUNA_CITACAO_HISTORICA)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("2 histórica(s)", resultado.summary)
        self.assertTrue(resultado.details)
        for detalhe in resultado.details:
            self.assertIn("seção datada herdada (2026-11-24)", detalhe)

    def test_citacao_de_lacunas_explica_data_na_frase_e_transicao(self):
        resultado = lacunas.run(Workspace(_repo(LACUNA_CITACAO_MOTIVOS)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("2 histórica(s)", resultado.summary)
        self.assertTrue(
            any("data na frase (2026-11-24)" in detalhe for detalhe in resultado.details),
            resultado.details,
        )
        self.assertTrue(
            any("transição (`" in detalhe for detalhe in resultado.details),
            resultado.details,
        )


class BloqueioDecisaoTests(unittest.TestCase):
    def test_ledger_proprio_do_wyd_ops_alimenta_status_e_dashboard(self):
        resultado = lacunas.run(Workspace(_repo(OPS_LEDGER_PROPRIO_OK)))
        self.assertTrue(resultado.ok, resultado.problems)
        # O ledger do wyd-ops fica fora do placar global (1 medida), mas alimenta a §9 do
        # status e o dashboard do sistema na `_conferir_bloqueios_decisoes`.
        self.assertIn("1 medidas", resultado.summary)

    def test_status_que_lista_fechada_como_nao_fechada_reprova(self):
        resultado = lacunas.run(Workspace(_repo(OPS_LEDGER_STATUS_NAO_FECHADA)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("OPS-01 é citada como não fechada" in p for p in resultado.problems),
            resultado.problems,
        )

    def test_status_que_aprova_bloqueada_reprova(self):
        resultado = lacunas.run(Workspace(_repo(OPS_LEDGER_STATUS_APROVADA)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any(
                "OPS-03 é citada como aprovada" in p and "ledger diz `bloqueada`" in p
                for p in resultado.problems
            ),
            resultado.problems,
        )

    def test_dashboard_com_contagem_divergente_reprova(self):
        resultado = lacunas.run(Workspace(_repo(OPS_LEDGER_DASHBOARD_DIVERGENTE)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("cita 3 lacunas fechadas" in p and "medido 2 no ledger" in p for p in resultado.problems),
            resultado.problems,
        )
