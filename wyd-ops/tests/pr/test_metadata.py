"""Testes de `pr metadata`: as três regras puras e o que `executar` faz sem escrever.

As regras são puras de propósito; o cliente falso fala só em memória, então nenhum teste toca a API.
"""

from __future__ import annotations

import unittest
from typing import Any

from wyd_ops.github import GitHubErro
from wyd_ops.pr import metadata

PR: dict[str, Any] = {"number": 7, "body": "Closes #5", "labels": [], "milestone": None}
ISSUE: dict[str, Any] = {"milestone": {"number": 3}}
ARQUIVOS: list[dict[str, Any]] = [{"filename": "wyd-docs/docs/index.md", "additions": 5, "deletions": 0}]


class ClienteFalso:
    """Lê um PR montado em memória; `422` na criação de rótulo é o caso real de "já existe"."""

    base = "https://api.github.com"

    def __init__(self, pr: dict[str, Any], arquivos: list[dict[str, Any]], issue: dict[str, Any]) -> None:
        self.pr = pr
        self.arquivos = arquivos
        self.issue = issue
        self.leituras: list[str] = []
        self.escritas: list[tuple[str, str, dict[str, Any]]] = []

    def get(self, caminho: str) -> Any:
        self.leituras.append(caminho)
        if "/files?" in caminho:
            pagina = int(caminho.rsplit("page=", 1)[1])
            return self.arquivos[(pagina - 1) * metadata.POR_PAGINA : pagina * metadata.POR_PAGINA]
        return self.pr if "/pulls/" in caminho else self.issue

    def post(self, caminho: str, corpo: dict[str, Any]) -> Any:
        self.escritas.append(("POST", caminho, corpo))
        if "/issues/" not in caminho:
            raise GitHubErro(f"POST {caminho} → 422: já existe", 422)
        return None

    def patch(self, caminho: str, corpo: dict[str, Any]) -> Any:
        self.escritas.append(("PATCH", caminho, corpo))
        return None


class AreasTests(unittest.TestCase):
    def test_prefixo_define_a_area(self) -> None:
        areas = metadata.areas_de(["crates/wyd-db/src/lib.rs"])

        self.assertEqual([area.nome for area in areas], ["area/wyd-db"])

    def test_arquivo_em_duas_areas_marca_as_duas(self) -> None:
        self.assertEqual(
            [area.nome for area in metadata.areas_de(["wyd-docs/docs/index.md", ".github/workflows/ci.yml"])],
            ["area/docs", "area/ci"],
        )

    def test_caminho_sem_prefixo_conhecido_nao_marca_area(self) -> None:
        self.assertEqual(metadata.areas_de(["README.md", "Cargo.toml"]), [])


class ConvencaoDoGitHubTests(unittest.TestCase):
    """O catálogo espelha o GitHub: `#1d76db` e `Sistema <sistema>` em toda área 1:1.

    `area/docs` e `area/ci` são a exceção registrada em `github-mapping.md` §2.1 (nome curto e
    descrição do prefixo). A lista fica fixa aqui para área nova não nascer fora da convenção.
    """

    EXCECOES = {
        "area/docs": "site MkDocs e a raiz de planejamento-1.0.0/",
        "area/ci": "workflows, actions e scripts de CI",
    }

    def test_cor_e_a_mesma_em_todas_as_areas(self) -> None:
        for area in metadata.AREAS:
            with self.subTest(area=area.nome):
                self.assertEqual(area.cor, "1d76db")

    def test_descricao_e_sistema_nome_ou_a_excecao_registrada(self) -> None:
        for area in metadata.AREAS:
            with self.subTest(area=area.nome):
                sistema = area.nome.removeprefix("area/")
                esperado = self.EXCECOES.get(area.nome, f"Sistema {sistema}")
                self.assertEqual(area.descricao, esperado)

    def test_as_excecoes_sao_so_as_duas_do_mapping(self) -> None:
        nomes = {area.nome for area in metadata.AREAS}

        self.assertEqual(nomes & set(self.EXCECOES), {"area/docs", "area/ci"})


class TamanhoTests(unittest.TestCase):
    def test_faixas_e_fronteiras(self) -> None:
        casos = {
            0: "size/XS",
            20: "size/XS",
            21: "size/S",
            100: "size/S",
            101: "size/M",
            400: "size/M",
            401: "size/L",
            1000: "size/L",
            1001: "size/XL",
        }
        for linhas, esperado in casos.items():
            with self.subTest(linhas=linhas):
                self.assertEqual(metadata.tamanho_de(linhas).nome, esperado)


class IssueFechadaTests(unittest.TestCase):
    def test_reconhece_as_tres_formas_e_o_plural(self) -> None:
        casos = {"Closes #12": 12, "closes #3": 3, "Fixes #7": 7, "Resolves #10": 10}
        for corpo, esperado in casos.items():
            with self.subTest(corpo=corpo):
                self.assertEqual(metadata.issue_fechada(corpo), esperado)

    def test_sem_referencia_nao_herda_nada(self) -> None:
        for corpo in ("", "Closes: nada", None, "veja #12"):
            with self.subTest(corpo=corpo):
                self.assertIsNone(metadata.issue_fechada(corpo))


class PlanoTests(unittest.TestCase):
    def test_marco_herdado_da_issue_fechada(self) -> None:
        plano = metadata.planejar(["README.md"], 10, [], None, 3)

        self.assertEqual(plano.marco, 3)

    def test_marco_definido_a_mao_nao_e_sobrescrito(self) -> None:
        self.assertIsNone(metadata.planejar(["README.md"], 10, [], 7, 3).marco)

    def test_issue_sem_marco_nao_inventa_marco(self) -> None:
        self.assertIsNone(metadata.planejar(["README.md"], 10, [], None, None).marco)

    def test_rotulo_ja_presente_nao_entra_de_novo(self) -> None:
        plano = metadata.planejar(["wyd-docs/docs/index.md"], 10, ["area/docs"], None, None)

        self.assertEqual([rotulo.nome for rotulo in plano.novos], ["size/XS"])


class ExecutarTests(unittest.TestCase):
    def test_dry_run_le_tudo_e_nao_escreve(self) -> None:
        cliente = ClienteFalso(PR, ARQUIVOS * 150, ISSUE)

        plano = metadata.executar("dono/repo", 7, "token", dry_run=True, cliente=cliente)

        self.assertEqual(len([c for c in cliente.leituras if "/files?" in c]), 2)
        self.assertEqual(cliente.escritas, [])
        self.assertEqual(plano.arquivos, 150)
        self.assertEqual([rotulo.nome for rotulo in plano.novos], ["area/docs", "size/L"])
        self.assertEqual(plano.marco, 3)

    def test_rotulo_que_ja_existe_nao_interrompe_a_escrita(self) -> None:
        cliente = ClienteFalso(PR, ARQUIVOS, ISSUE)

        plano = metadata.executar("dono/repo", 7, "token", cliente=cliente)

        escritas = [(metodo, caminho) for metodo, caminho, _ in cliente.escritas]
        self.assertIn(("POST", "/repos/dono/repo/issues/7/labels"), escritas)
        self.assertIn(("PATCH", "/repos/dono/repo/issues/7"), escritas)
        self.assertEqual(plano.marco, 3)


if __name__ == "__main__":
    unittest.main()
