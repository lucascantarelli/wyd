"""Testes do domínio `pinos` do gate.

Fixtures em `fixtures_pinos.py`; a árvore temporária vem de `arvore._repo`.
"""

from __future__ import annotations

import unittest

from wyd_ops.gate.checks import (
    pinos,
)
from wyd_ops.gate.workspace import Workspace

from ..arvore import _repo
from ..fixtures_pinos import (
    PINOS_ACTION_POR_TAG,
    PINOS_DIGEST_DIVERGENTE,
    PINOS_IMAGEM_COM_PORTA,
    PINOS_IMAGEM_INLINE,
    PINOS_IMAGEM_SEM_DIGEST,
    PINOS_MESMO_DIGEST,
    PINOS_OK,
    PINOS_RUN_QUE_NAO_PUXA,
    PINOS_WORKFLOW_SEM_DIGEST,
)


class PinoTests(unittest.TestCase):
    def test_action_por_sha_e_imagem_por_digest_passam(self):
        resultado = pinos.run(Workspace(_repo(PINOS_OK)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("2 referência(s) de action", resultado.summary)
        self.assertIn("5 de imagem", resultado.summary)

    def test_action_do_repositorio_e_alias_de_estagio_ficam_fora(self):
        resultado = pinos.run(Workspace(_repo(PINOS_OK)))
        self.assertFalse(any("docs-check" in problema for problema in resultado.problems), resultado.problems)
        self.assertFalse(any("FROM gate" in problema for problema in resultado.problems))

    def test_action_por_tag_reprova_com_arquivo_e_linha(self):
        resultado = pinos.run(Workspace(_repo(PINOS_ACTION_POR_TAG)))
        self.assertFalse(resultado.ok)
        self.assertEqual(len(resultado.problems), 1, resultado.problems)
        self.assertIn("ci.yml:", resultado.problems[0])
        self.assertIn("action sem SHA de 40 hex: actions/checkout@v4", resultado.problems[0])

    def test_imagem_de_dockerfile_sem_digest_reprova(self):
        resultado = pinos.run(Workspace(_repo(PINOS_IMAGEM_SEM_DIGEST)))
        self.assertFalse(resultado.ok)
        self.assertIn("imagem sem digest: python:3.15-slim", resultado.problems[0])
        self.assertIn("Dockerfile", resultado.problems[0])

    def test_imagem_citada_no_workflow_sem_digest_reprova(self):
        resultado = pinos.run(Workspace(_repo(PINOS_WORKFLOW_SEM_DIGEST)))
        self.assertFalse(resultado.ok)
        self.assertIn("imagem sem digest: rhysd/actionlint:1.7.12", resultado.problems[0])

    def test_imagem_na_mesma_linha_do_docker_run_sem_digest_reprova(self):
        resultado = pinos.run(Workspace(_repo(PINOS_IMAGEM_INLINE)))
        self.assertFalse(resultado.ok)
        self.assertIn("imagem sem digest: rhysd/actionlint:1.7.12", resultado.problems[0])

    def test_imagem_com_porta_no_registro_sem_digest_reprova(self):
        resultado = pinos.run(Workspace(_repo(PINOS_IMAGEM_COM_PORTA)))
        self.assertFalse(resultado.ok)
        self.assertIn("imagem sem digest: registro:5000/acoes/actionlint:1.7.12", resultado.problems[0])

    def test_linha_de_run_que_nao_puxa_imagem_nao_reprova(self):
        # `docker buildx build` e `echo` citam a tag sem `docker run`/`docker pull`.
        resultado = pinos.run(Workspace(_repo(PINOS_RUN_QUE_NAO_PUXA)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertEqual(resultado.problems, [])

    def test_mesma_imagem_com_digest_diferente_entre_compose_e_workflow_reprova(self):
        resultado = pinos.run(Workspace(_repo(PINOS_DIGEST_DIVERGENTE)))
        self.assertFalse(resultado.ok)
        self.assertEqual(len(resultado.problems), 1, resultado.problems)
        self.assertIn("docker-compose.yml:", resultado.problems[0])
        self.assertIn("imagem postgres com digest divergente", resultado.problems[0])
        # Os dois digests aparecem na mensagem: o do uso e o do primeiro uso do repositório.
        self.assertIn("postgres:17@sha256:97fb", resultado.problems[0])
        self.assertIn("esperado postgres:19-alpine@sha256:cac45fb", resultado.problems[0])

    def test_mesma_imagem_com_o_mesmo_digest_nos_dois_lados_passa(self):
        resultado = pinos.run(Workspace(_repo(PINOS_MESMO_DIGEST)))
        self.assertTrue(resultado.ok, resultado.problems)

    def test_imagem_do_repositorio_nao_e_pin_de_terceiro(self):
        # O fixture usa a imagem do próprio projeto sem digest: se ela fosse
        # tratada como pin de terceiro, o domínio reprovaria com problema.
        resultado = pinos.run(Workspace(_repo(PINOS_OK)))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertEqual(resultado.problems, [])
