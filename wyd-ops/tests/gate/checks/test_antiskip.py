"""Testes do domínio `antiskip` do gate.

Fixtures em `fixtures_antiskip.py`; a árvore temporária vem de `arvore._repo`. Cada caso é uma
violação nomeada, porque o gate existe para reprovar exatamente estas formas.
"""

from __future__ import annotations

import unittest

from wyd_ops.gate.checks import antiskip
from wyd_ops.gate.workspace import Workspace

from ..arvore import _repo
from ..fixtures_antiskip import (
    ANTISKIP_ALVO_ISENTO,
    ANTISKIP_ALVO_SEM_CAP,
    ANTISKIP_CAP_SEM_ALVO,
    ANTISKIP_DATABASE_URL,
    ANTISKIP_IGNORE,
    ANTISKIP_IGNORE_FORA,
    ANTISKIP_OK,
    ANTISKIP_SEM_MATRIZ,
    ANTISKIP_SILENCIO,
    ANTISKIP_SKIP,
)


class AntiSkipTests(unittest.TestCase):
    def test_aceite_limpo_passa_e_lista_o_que_leu(self):
        resultado = antiskip.run(Workspace(_repo(ANTISKIP_OK)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("2 fonte(s) do aceite varrido(s)", resultado.summary)
        self.assertIn("2 linha(s) `CAP-nn`", resultado.summary)
        self.assertTrue(
            any(detalhe.startswith("lido crates/wyd-db/tests/") for detalhe in resultado.details),
            resultado.details,
        )

    def test_ignore_reprova_com_arquivo_e_linha(self):
        resultado = antiskip.run(Workspace(_repo(ANTISKIP_IGNORE)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any(
                "contrato_migrations.rs:2" in problema and "#[ignore]" in problema
                for problema in resultado.problems
            ),
            resultado.problems,
        )

    def test_ignore_fora_do_aceite_reprova(self):
        resultado = antiskip.run(Workspace(_repo(ANTISKIP_IGNORE_FORA)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any(
                "crates/wyd-launcher/tests/paridade_local.rs:2" in problema and "fora do aceite" in problema
                for problema in resultado.problems
            ),
            resultado.problems,
        )

    def test_marcador_skip_reprova(self):
        resultado = antiskip.run(Workspace(_repo(ANTISKIP_SKIP)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("marcador `SKIP`" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_guarda_de_ambiente_que_retorna_reprova(self):
        resultado = antiskip.run(Workspace(_repo(ANTISKIP_SILENCIO)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("pulo silencioso" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_database_url_reprova(self):
        resultado = antiskip.run(Workspace(_repo(ANTISKIP_DATABASE_URL)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("DATABASE_URL" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_capacidade_sem_alvo_reprova(self):
        resultado = antiskip.run(Workspace(_repo(ANTISKIP_CAP_SEM_ALVO)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("CAP-01" in problema and "sem alvo" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_alvo_do_indice_sem_capacidade_reprova(self):
        resultado = antiskip.run(Workspace(_repo(ANTISKIP_ALVO_SEM_CAP)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("reversibilidade_pg" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_isencao_vem_da_pagina_dona(self):
        resultado = antiskip.run(Workspace(_repo(ANTISKIP_ALVO_ISENTO)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertTrue(
            any("isento `reversibilidade_pg`" in detalhe for detalhe in resultado.details),
            resultado.details,
        )

    def test_matriz_ausente_reprova_sem_inventar(self):
        resultado = antiskip.run(Workspace(_repo(ANTISKIP_SEM_MATRIZ)))
        self.assertFalse(resultado.ok)
        self.assertIn("arquivo ausente", resultado.summary)


if __name__ == "__main__":
    unittest.main()
