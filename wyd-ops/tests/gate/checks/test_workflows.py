"""Testes do domínio `workflows` do gate.

Fixtures em `fixtures_workflows.py`; a árvore temporária vem de `arvore._repo`.
"""

from __future__ import annotations

import unittest

from wyd_ops.gate.checks import (
    workflows,
)
from wyd_ops.gate.workspace import Workspace

from ..arvore import _repo
from ..fixtures_workflows import (
    WORKFLOWS_ARQUIVO_INEXISTENTE,
    WORKFLOWS_FORA_DE_ESCOPO,
    WORKFLOWS_HISTORICO,
    WORKFLOWS_JOB_INEXISTENTE,
    WORKFLOWS_NOME_INEXISTENTE,
    WORKFLOWS_NOME_SEM_CONTEXTO,
    WORKFLOWS_OK,
    WORKFLOWS_REMOVIDO_SEM_CONTEXTO,
    WORKFLOWS_SECAO_DATADA,
    WORKFLOWS_TOOLCHAIN_DIVERGENTE,
    WORKFLOWS_TOOLCHAIN_IGUAL,
)


class WorkflowsTests(unittest.TestCase):
    def test_inventario_le_arquivos_jobs_e_nomes(self):
        inv = workflows.inventario(Workspace(_repo(WORKFLOWS_OK)))
        self.assertEqual(inv.arquivos, ("ci.yml", "pages.yml"))
        self.assertIn("gate-code", inv.jobs)
        self.assertIn("gate-docs", inv.nomes)
        self.assertIn("notificar resultado", inv.nomes)

    def test_citacao_que_existe_passa(self):
        resultado = workflows.run(Workspace(_repo(WORKFLOWS_OK)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("2 citação(ões) de arquivo e 2 de job", resultado.summary)

    def test_arquivo_inexistente_reprova(self):
        resultado = workflows.run(Workspace(_repo(WORKFLOWS_ARQUIVO_INEXISTENTE)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any(
                "pagina.md:3" in problema
                and "`.github/workflows/security.yml`" in problema
                and "não existe em .github/workflows/" in problema
                for problema in resultado.problems
            ),
            resultado.problems,
        )

    def test_nome_de_arquivo_do_diretorio_conta_sem_a_palavra_workflow(self):
        resultado = workflows.run(Workspace(_repo(WORKFLOWS_NOME_SEM_CONTEXTO)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("2 citação(ões) de arquivo e 0 de job", resultado.summary)

    def test_nome_removido_sem_contexto_isenta_pela_marca(self):
        resultado = workflows.run(Workspace(_repo(WORKFLOWS_REMOVIDO_SEM_CONTEXTO)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("1 isenta(s)", resultado.summary)
        self.assertTrue(
            any("`code.yml`" in detalhe and "marca de registro" in detalhe for detalhe in resultado.details),
            resultado.details,
        )

    def test_nome_solto_inexistente_reprova(self):
        resultado = workflows.run(Workspace(_repo(WORKFLOWS_NOME_INEXISTENTE)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("cita o workflow `code.yml`" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_marca_de_registro_isenta(self):
        resultado = workflows.run(Workspace(_repo(WORKFLOWS_HISTORICO)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("1 isenta(s)", resultado.summary)
        self.assertTrue(
            any("marca de registro" in detalhe and "removid" in detalhe for detalhe in resultado.details),
            resultado.details,
        )

    def test_secao_datada_isenta_sem_marca(self):
        resultado = workflows.run(Workspace(_repo(WORKFLOWS_SECAO_DATADA)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertTrue(
            any("seção datada (2026-11-26)" in detalhe for detalhe in resultado.details),
            resultado.details,
        )

    def test_job_inexistente_reprova(self):
        resultado = workflows.run(Workspace(_repo(WORKFLOWS_JOB_INEXISTENTE)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("cita o job `gate-imagens`" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_yaml_que_nao_e_workflow_fica_fora(self):
        resultado = workflows.run(Workspace(_repo(WORKFLOWS_FORA_DE_ESCOPO)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("0 citação(ões) de arquivo e 0 de job", resultado.summary)
        self.assertIn("0 isenta(s)", resultado.summary)

    def test_default_de_toolchain_bate_com_o_canal(self):
        resultado = workflows.run(Workspace(_repo(WORKFLOWS_TOOLCHAIN_IGUAL)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn(
            "2 default(s) de toolchain conferido(s) com rust-toolchain.toml (canal 1.100.1)",
            resultado.summary,
        )

    def test_default_de_toolchain_divergente_reprova(self):
        resultado = workflows.run(Workspace(_repo(WORKFLOWS_TOOLCHAIN_DIVERGENTE)))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any(
                "setup-rust/action.yml" in problema
                and "default da toolchain é 1.100.0" in problema
                and "rust-toolchain.toml declara 1.100.1" in problema
                for problema in resultado.problems
            ),
            resultado.problems,
        )

    def test_action_sem_input_de_toolchain_fica_fora(self):
        dados = {
            chave: valor for chave, valor in WORKFLOWS_TOOLCHAIN_IGUAL.items() if "testes-rust" not in chave
        }
        resultado = workflows.run(Workspace(_repo(dados)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("1 default(s) de toolchain conferido(s)", resultado.summary)
