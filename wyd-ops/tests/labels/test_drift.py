"""Testes de `labels drift`: a comparação pura e a leitura paginada, sem tocar a API.

O cliente falso fala só em memória e registra cada caminho lido: nenhum teste precisa de rede, token ou
repositório real, e a asserção de "só leitura" é a lista de escritas vazia.
"""

from __future__ import annotations

import json
import os
import unittest
from typing import Any
from unittest import mock

from typer.testing import CliRunner

from wyd_ops.cli import app
from wyd_ops.labels import drift
from wyd_ops.pr.metadata import Area

ALPHA = Area("area/alpha", "1d76db", "Sistema alpha", ("alpha/",))
BETA = Area("area/beta", "1d76db", "Sistema beta", ("beta/",))


class ClienteFalso:
    """Serve labels e itens de memória, página a página, e conta qualquer escrita."""

    base = "https://api.github.com"

    def __init__(self, rotulos: list[dict[str, Any]], itens: list[dict[str, Any]] | None = None) -> None:
        self.rotulos = rotulos
        self.itens = itens or []
        self.leituras: list[str] = []
        self.escritas: list[tuple[str, str, dict[str, Any]]] = []

    def get(self, caminho: str) -> Any:
        self.leituras.append(caminho)
        fonte = self.rotulos if "/labels" in caminho else self.itens
        pagina = int(caminho.rsplit("page=", 1)[1])
        return fonte[(pagina - 1) * drift.POR_PAGINA : pagina * drift.POR_PAGINA]

    def post(self, caminho: str, corpo: dict[str, Any]) -> Any:
        self.escritas.append(("POST", caminho, corpo))
        return None

    def patch(self, caminho: str, corpo: dict[str, Any]) -> Any:
        self.escritas.append(("PATCH", caminho, corpo))
        return None

    def put(self, caminho: str, corpo: dict[str, Any], *, idempotente: bool = False) -> Any:
        self.escritas.append(("PUT", caminho, corpo))
        return None


def _rotulo(nome: str, cor: str = "1d76db", descricao: str = "Sistema alpha") -> dict[str, Any]:
    return {"name": nome, "color": cor, "description": descricao}


def _itens(rotulos: list[str], quantidade: int) -> list[dict[str, Any]]:
    return [
        {"number": numero, "labels": [{"name": nome} for nome in rotulos]} for numero in range(quantidade)
    ]


class ComparacaoTests(unittest.TestCase):
    def test_catalogo_e_repositorio_iguais_nao_geram_divergencia(self) -> None:
        reais = {"area/alpha": drift.Rotulo("area/alpha", "1d76db", "Sistema alpha", 2)}

        self.assertEqual(drift.comparar([ALPHA], reais), ())

    def test_area_sem_label_no_github_vira_ausente(self) -> None:
        divergencias = drift.comparar([ALPHA], {})

        self.assertEqual([divergencia.tipo for divergencia in divergencias], ["ausente"])
        self.assertIn("nenhuma label no GitHub", divergencias[0].linha())
        # Do lado que não existe o JSON diz `null`, em vez de inventar cor, descrição ou uso.
        self.assertIsNone(divergencias[0].como_dicionario()["github"])

    def test_cor_divergente_mostra_as_duas_cores(self) -> None:
        reais = {"area/alpha": drift.Rotulo("area/alpha", "5319e7", "Sistema alpha", 4)}

        divergencias = drift.comparar([ALPHA], reais)

        self.assertEqual([divergencia.tipo for divergencia in divergencias], ["cor"])
        linha = divergencias[0].linha()
        self.assertIn("5319e7", linha)
        self.assertIn("1d76db", linha)
        self.assertIn("uso 4", linha)

    def test_descricao_divergente_mostra_as_duas_descricoes(self) -> None:
        reais = {"area/alpha": drift.Rotulo("area/alpha", "1d76db", "descrição antiga", 1)}

        divergencias = drift.comparar([ALPHA], reais)

        self.assertEqual([divergencia.tipo for divergencia in divergencias], ["descrição"])
        self.assertIn("descrição antiga", divergencias[0].linha())
        self.assertIn("Sistema alpha", divergencias[0].linha())

    def test_area_sem_uso_aparece_como_divergencia(self) -> None:
        reais = {"area/alpha": drift.Rotulo("area/alpha", "1d76db", "Sistema alpha", 0)}

        divergencias = drift.comparar([ALPHA], reais)

        self.assertEqual([divergencia.tipo for divergencia in divergencias], ["sem-uso"])
        self.assertIn("nenhum item carrega a label", divergencias[0].linha())

    def test_rotulo_area_fora_do_catalogo_vira_extra_com_o_uso(self) -> None:
        reais = {
            "area/alpha": drift.Rotulo("area/alpha", "1d76db", "Sistema alpha", 2),
            "area/antiga": drift.Rotulo("area/antiga", "0e8a16", "site antigo", 3),
        }

        divergencias = drift.comparar([ALPHA], reais)

        self.assertEqual(
            [(divergencia.tipo, divergencia.nome) for divergencia in divergencias], [("extra", "area/antiga")]
        )
        self.assertIn("uso 3", divergencias[0].linha())

    def test_rotulo_fora_do_escopo_area_nao_conta_como_extra(self) -> None:
        reais = {
            "area/alpha": drift.Rotulo("area/alpha", "1d76db", "Sistema alpha", 2),
            "size/XS": drift.Rotulo("size/XS", "3cbf00", "até 20 linhas", 9),
            "fase/1": drift.Rotulo("fase/1", "1d76db", "fase", 7),
        }

        self.assertEqual(drift.comparar([ALPHA], reais), ())

    def test_uma_area_com_cor_e_descricao_erradas_gera_as_duas_entradas(self) -> None:
        reais = {"area/alpha": drift.Rotulo("area/alpha", "0e8a16", "outra", 1)}

        self.assertEqual(
            [divergencia.tipo for divergencia in drift.comparar([ALPHA, BETA], reais)],
            ["cor", "descrição", "ausente"],
        )


class LeituraTests(unittest.TestCase):
    def test_conta_o_uso_por_item_e_percorre_as_paginas(self) -> None:
        itens = _itens(["area/alpha"], drift.POR_PAGINA) + _itens(["area/alpha", "size/XS"], 1)
        cliente = ClienteFalso([_rotulo("area/alpha")], itens)

        reais, total = drift.ler(cliente, "dono/repo")

        self.assertEqual(total, drift.POR_PAGINA + 1)
        self.assertEqual(reais["area/alpha"].uso, drift.POR_PAGINA + 1)
        # Duas páginas de itens (100 + 1) e uma de labels (a lista coube inteira na primeira).
        self.assertEqual(len(cliente.leituras), 3)

    def test_label_sem_descricao_vira_texto_vazio_e_nao_nulo(self) -> None:
        cliente = ClienteFalso([{"name": "area/alpha", "color": "1d76db", "description": None}])

        reais, _ = drift.ler(cliente, "dono/repo")

        self.assertEqual(reais["area/alpha"].descricao, "")

    def test_executar_nao_escreve_nada(self) -> None:
        cliente = ClienteFalso([_rotulo("area/alpha")], _itens(["area/alpha"], 1))

        relatorio = drift.executar("dono/repo", "token", cliente, catalogo=[ALPHA])

        self.assertEqual(cliente.escritas, [])
        self.assertTrue(relatorio.ok)
        self.assertIn("catálogo e repositório concordam", relatorio.resumo())


class ComandoTests(unittest.TestCase):
    def test_sem_token_sai_com_2(self) -> None:
        ambiente = {chave: valor for chave, valor in os.environ.items() if chave != "GITHUB_TOKEN"}
        resultado = CliRunner().invoke(app, ["labels", "drift", "--repo", "dono/repo"], env=ambiente)

        self.assertEqual(resultado.exit_code, 2)
        self.assertIn("GITHUB_TOKEN", resultado.output)

    def test_json_lista_as_divergencias_e_sai_com_1(self) -> None:
        divergencia = drift.Divergencia(
            "cor",
            drift.Rotulo("area/alpha", "1d76db", "Sistema alpha"),
            drift.Rotulo("area/alpha", "5319e7", "Sistema alpha", 4),
        )
        relatorio = drift.Relatorio(1, 1, 1, (divergencia,))
        ambiente = {**os.environ, "REPOSITORIO": "dono/repo", "GITHUB_TOKEN": "token"}
        with mock.patch.object(drift, "executar", return_value=relatorio):
            resultado = CliRunner().invoke(app, ["labels", "drift", "--json"], env=ambiente)

        self.assertEqual(resultado.exit_code, 1)
        payload = json.loads(resultado.output)
        self.assertFalse(payload["ok"])
        self.assertIn("divergência", payload["summary"])
        # Chave em inglês, `snake_case`, como no resto do CLI: nada de `tipo`/`no_catalogo` misturado
        # com `catalog`/`items`.
        self.assertEqual(
            sorted(payload),
            ["areas", "divergences", "items", "labels", "ok", "summary"],
        )
        divergencia_json = payload["divergences"][0]
        self.assertEqual(sorted(divergencia_json), ["catalog", "github", "name", "type"])
        self.assertEqual(divergencia_json["type"], "cor")
        self.assertEqual(divergencia_json["name"], "area/alpha")
        self.assertEqual(divergencia_json["github"]["color"], "5319e7")
        self.assertEqual(divergencia_json["github"]["usage"], 4)
        self.assertEqual(divergencia_json["catalog"]["color"], "1d76db")
        self.assertEqual(divergencia_json["catalog"]["description"], "Sistema alpha")

    def test_saida_humana_mostra_o_tipo_entre_colchetes(self) -> None:
        divergencia = drift.Divergencia(
            "cor",
            drift.Rotulo("area/alpha", "1d76db", "Sistema alpha"),
            drift.Rotulo("area/alpha", "5319e7", "Sistema alpha", 4),
        )
        relatorio = drift.Relatorio(1, 1, 1, (divergencia,))
        ambiente = {**os.environ, "REPOSITORIO": "dono/repo", "GITHUB_TOKEN": "token"}
        with mock.patch.object(drift, "executar", return_value=relatorio):
            resultado = CliRunner().invoke(app, ["labels", "drift"], env=ambiente)

        self.assertEqual(resultado.exit_code, 1)
        # O console quebra linha na largura disponível: a asserção é sobre o texto, não sobre o layout.
        texto = " ".join(resultado.output.split())
        # `[cor]` é o tipo da divergência: sem escape o Rich o leria como marcação e o sumiria.
        self.assertIn("[cor]", texto)
        self.assertIn("5319e7", texto)
        self.assertIn("uso 4", texto)


if __name__ == "__main__":
    unittest.main()
