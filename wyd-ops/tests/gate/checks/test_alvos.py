"""Testes do domínio `alvos` do gate.

Fixtures em `fixtures_alvos.py`; a árvore temporária vem de `arvore._repo`.
"""

from __future__ import annotations

import unittest

from wyd_ops.gate.checks import (
    alvos,
)
from wyd_ops.gate.workspace import Workspace

from ..arvore import _repo
from ..fixtures_alvos import (
    ALVOS_COMANDO_INEXISTENTE,
    ALVOS_COMANDO_PLANEJADO,
    ALVOS_COMANDO_PLANEJADO_SEM_MARCA,
    ALVOS_GUIA_SEM_TABELA,
    ALVOS_MANIFESTO_QUEBRADO,
    ALVOS_OK,
    ALVOS_OUTRO_CRATE,
    ALVOS_PLANEJADO_JA_EXECUTADO,
    ALVOS_PROSA_INEXISTENTE,
    ALVOS_SEM_BLOCO_TEST,
    ALVOS_PROSA_OK,
    ALVOS_SEM_PLANEJADOS,
    ALVOS_TABELA_INEXISTENTE,
    ALVOS_TEST_SEM_COMANDO,
)


class AlvoTests(unittest.TestCase):
    def test_cargo_e_o_comando_concordam(self):
        resultado = alvos.run(Workspace(_repo(ALVOS_OK)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("2 alvo(s)", resultado.summary)

    def test_alvo_por_nivel_sem_bloco_test(self):
        # Cargo descobre `tests/<nível>.rs`; o manifesto pode não ter `[[test]]`.
        resultado = alvos.run(Workspace(_repo(ALVOS_SEM_BLOCO_TEST)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("2 alvo(s)", resultado.summary)

    def test_tabela_nao_reprova_mesmo_com_nome_desconhecido(self):
        resultado = alvos.run(Workspace(_repo(ALVOS_TABELA_INEXISTENTE)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertTrue(any("nota" in linha and "contrato_forma" in linha for linha in resultado.details))

    def test_comando_com_alvo_inexistente_reprova(self):
        resultado = alvos.run(Workspace(_repo(ALVOS_COMANDO_INEXISTENTE)))
        self.assertFalse(resultado.ok)
        self.assertEqual(len(resultado.problems), 2)
        self.assertIn("contrato_forma", resultado.problems[0])
        self.assertIn("alvo_fantasma", resultado.problems[1])
        self.assertIn("guia-teste/index.md §1", resultado.problems[0])

    def test_prosa_com_lista_e_com_lixo_fora_do_nome_de_alvo(self):
        resultado = alvos.run(Workspace(_repo(ALVOS_PROSA_OK)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("3 token(s) descartado(s) em prosa", resultado.summary)
        descartes = [linha for linha in resultado.details if linha.startswith("ignorado")]
        self.assertEqual(len(descartes), 3)

    def test_test_sem_cargo_test_aparece_em_details_sem_reprovar(self):
        resultado = alvos.run(Workspace(_repo(ALVOS_TEST_SEM_COMANDO)))
        baseline = alvos.run(Workspace(_repo(ALVOS_OK)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertEqual(resultado.summary.split(" citação")[0], baseline.summary.split(" citação")[0])
        self.assertIn("3 `--test` fora de comando de teste", resultado.summary)
        descartes = [linha for linha in resultado.details if "--test" in linha and "cargo test" in linha]
        self.assertEqual(len(descartes), 3)
        self.assertIn("pagina.md:3", descartes[0])
        self.assertIn("alvo_fantasma", descartes[2])

    def test_prosa_com_alvo_inexistente_vira_detalhe(self):
        resultado = alvos.run(Workspace(_repo(ALVOS_PROSA_INEXISTENTE)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertTrue(any("nota" in linha and "contrato_forma" in linha for linha in resultado.details))

    def test_comando_de_alvo_planejado_em_dod_pendente_passa(self):
        resultado = alvos.run(Workspace(_repo(ALVOS_COMANDO_PLANEJADO)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertTrue(
            any("WYDDB-028.md:5" in linha and "planejado" in linha for linha in resultado.details)
        )
        self.assertTrue(any("docs/guia-teste/index.md` §1" in linha for linha in resultado.details))

    def test_comando_de_alvo_planejado_sem_marca_reprova(self):
        resultado = alvos.run(Workspace(_repo(ALVOS_COMANDO_PLANEJADO_SEM_MARCA)))
        self.assertFalse(resultado.ok)
        self.assertIn("alvo planejado `contrato_catalogo`", resultado.problems[0])

    def test_planejado_vem_da_tabela_e_deixa_de_valer_quando_ela_muda(self):
        resultado = alvos.run(Workspace(_repo(ALVOS_PLANEJADO_JA_EXECUTADO)))
        self.assertFalse(resultado.ok)
        self.assertIn("contrato_catalogo", resultado.problems[0])
        self.assertIn("nem está planejado", resultado.problems[0])

    def test_comando_quebrado_com_manifest_path_reprova(self):
        resultado = alvos.run(Workspace(_repo(ALVOS_MANIFESTO_QUEBRADO)))
        self.assertFalse(resultado.ok)
        self.assertIn("contrato_forma", resultado.problems[0])
        self.assertIn("SKILL.md:4", resultado.problems[0])

    def test_comando_de_outro_crate_fica_fora(self):
        # `sistema_pg` é `[[test]]` do `wyd-db`: mesmo assim, `-p wyd-protocol` tira o comando do
        # escopo e ele não pode sair como `ok` nem reprovar por nome.
        resultado = alvos.run(Workspace(_repo(ALVOS_OUTRO_CRATE)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertTrue(
            any("fora do crate" in linha and "wyd-protocol" in linha for linha in resultado.details)
        )
        self.assertFalse(
            any(
                linha.startswith("ok ") and "provar/SKILL.md" in linha and "sistema_pg" in linha
                for linha in resultado.details
            )
        )
        self.assertIn("1 fora do crate", resultado.summary)

    def test_guia_sem_tabela_de_alvos_acusa(self):
        resultado = alvos.run(Workspace(_repo(ALVOS_GUIA_SEM_TABELA)))
        self.assertFalse(resultado.ok)
        self.assertIn("guia-teste/index.md", resultado.summary)

    def test_tabela_sem_linha_planejada_e_estado_valido(self):
        resultado = alvos.run(Workspace(_repo(ALVOS_SEM_PLANEJADOS)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("0 em `docs/guia-teste/index.md` §1", resultado.summary)
