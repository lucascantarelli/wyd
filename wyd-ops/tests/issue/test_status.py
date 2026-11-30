"""Testes de `issue status`: as regras puras e o que `--dry-run` não escreve.

Nenhum teste fala com o GitHub: o cliente falso registra as chamadas e devolve a issue em memória.
"""

from __future__ import annotations

import json
import unittest
from typing import Any
from unittest import mock

from wyd_ops import github as cliente
from wyd_ops.issue import status as estado

from ..test_github import ClienteFalso as TransporteFalso
from ..test_github import Resposta, falha


def com_label(*nomes: str) -> dict[str, Any]:
    """Issue mínima com as labels informadas."""
    return {"number": 1, "labels": [{"name": nome} for nome in nomes]}


class ClienteFalso:
    """Registra o que seria chamado; devolve a issue montada em memória."""

    base = "https://api.github.com"

    def __init__(self, issue: dict[str, Any]) -> None:
        self.issue = issue
        self.chamadas: list[tuple[str, str]] = []

    def get(self, caminho: str) -> Any:
        self.chamadas.append(("GET", caminho))
        return self.issue

    def put(self, caminho: str, corpo: dict[str, Any], **_: Any) -> Any:
        self.chamadas.append(("PUT", caminho))
        return None


class ConjuntoTests(unittest.TestCase):
    def test_troca_de_estado_vai_numa_lista_final_so(self) -> None:
        conjunto = estado.next_label_set(
            [{"name": "area/wyd-ops"}, {"name": "estado/proposta"}, {"name": "fase/5"}],
            "estado/aceita",
        )

        self.assertTrue(conjunto.changed)
        self.assertEqual(conjunto.labels, ("area/wyd-ops", "fase/5", "estado/aceita"))

    def test_estado_ja_aplicado_nao_gera_chamada(self) -> None:
        conjunto = estado.next_label_set(
            [{"name": "area/wyd-ops"}, {"name": "estado/aceita"}], "estado/aceita"
        )

        self.assertFalse(conjunto.changed)

    def test_avancar_remove_a_label_lateral(self) -> None:
        conjunto = estado.next_label_set(
            [{"name": "estado/bloqueada"}, {"name": "estado/aceita"}], "estado/em-andamento"
        )

        self.assertEqual(conjunto.labels, ("estado/em-andamento",))


class EcoTests(unittest.TestCase):
    def test_eco_do_proprio_script_e_ignorado(self) -> None:
        eco = {"action": "unlabeled", "sender": {"login": "github-actions[bot]"}}

        self.assertTrue(estado.is_self_event(eco))
        self.assertTrue(estado.is_self_event({**eco, "action": "labeled"}))

    def test_evento_humano_e_outra_acao_nao_sao_eco(self) -> None:
        humano = {"action": "labeled", "sender": {"login": "lucascantarelli"}}

        self.assertFalse(estado.is_self_event(humano))
        self.assertFalse(
            estado.is_self_event({**humano, "sender": {"login": "github-actions[bot]"}, "action": "opened"})
        )
        self.assertFalse(estado.is_self_event({"action": "unlabeled"}))


class UnlabeledTests(unittest.TestCase):
    def test_com_outra_label_de_estado_presente_nao_volta_para_a_fila(self) -> None:
        self.assertEqual(
            estado.plan_unlabeled(com_label("estado/em-revisao")),
            estado.Desvio(None, "estado/em-revisao"),
        )

    def test_sem_label_de_estado_volta_para_a_fila(self) -> None:
        self.assertEqual(estado.plan_unlabeled(com_label()), estado.Desvio("estado/proposta", None))


class SequenciaTests(unittest.TestCase):
    def test_issue_fechada_e_terminal(self) -> None:
        self.assertTrue(estado.is_closed_issue({"state": "closed"}))
        self.assertFalse(estado.is_closed_issue({"state": "open"}))
        self.assertFalse(estado.is_closed_issue({}))

    def test_reabrir_retoma_o_ultimo_estado_nao_lateral(self) -> None:
        self.assertEqual(estado.retomada(com_label("estado/em-revisao")), "estado/em-revisao")
        self.assertEqual(estado.retomada(com_label("estado/bloqueada", "estado/aceita")), "estado/aceita")
        self.assertEqual(estado.retomada(com_label("estado/bloqueada")), "estado/proposta")

    def test_em_revisao_nao_regride_para_em_andamento(self) -> None:
        self.assertFalse(estado.can_advance("estado/em-revisao", "estado/em-andamento"))
        self.assertTrue(estado.can_advance("estado/em-andamento", "estado/em-revisao"))
        self.assertTrue(estado.can_advance("estado/em-revisao", "estado/bloqueada"))


class TransicaoTests(unittest.TestCase):
    def _ambiente(self, **mudancas: Any) -> estado.Ambiente:
        dados: dict[str, Any] = {"evento": "issues", "repo": "dono/repo", "token": "token"}
        dados.update(mudancas)
        return estado.Ambiente(**dados)

    def test_dry_run_declara_a_troca_sem_chamar_a_api(self) -> None:
        duble = ClienteFalso(com_label("estado/proposta"))
        linhas: list[str] = []
        transicao = estado.Transicao(duble, self._ambiente(dry_run=True), saida=linhas.append)

        transicao.aplicar(com_label("estado/proposta"), "estado/aceita")

        self.assertEqual(duble.chamadas, [])
        self.assertEqual(linhas, ["#1: estado/proposta → estado/aceita (troca atômica, --dry-run)"])

    def test_evento_de_label_le_uma_vez_e_troca_em_um_put(self) -> None:
        duble = ClienteFalso(com_label("estado/proposta"))
        transicao = estado.Transicao(duble, self._ambiente(), saida=lambda _: None)

        transicao.lidar_issue(
            {
                "action": "labeled",
                "label": {"name": "estado/aceita"},
                "sender": {"login": "lucascantarelli"},
                "issue": {"number": 1},
            }
        )

        self.assertEqual(
            duble.chamadas,
            [("GET", "/repos/dono/repo/issues/1"), ("PUT", "/repos/dono/repo/issues/1/labels")],
        )

    def test_sem_project_token_o_espelho_avisa_e_nao_falha(self) -> None:
        duble = ClienteFalso(com_label("estado/aceita"))
        linhas: list[str] = []
        transicao = estado.Transicao(duble, self._ambiente(), saida=linhas.append)

        transicao.espelhar({"number": 1}, "Pronto")

        self.assertEqual(linhas, ["::notice::PROJECT_TOKEN ausente; Status do Project não sincronizado."])


class RetryNaFronteiraHTTPTests(unittest.TestCase):
    """A transição inteira com o cliente real: só o `urlopen` é falso.

    O caminho é o do job `sincronizar`: evento de label → `GET` da issue → `PUT` do conjunto de
    labels → `Status`. A fronteira HTTP entrega a falha transitória e o teste exige que a transição
    termine; com `502` persistente, a exceção tem de subir com o último status.
    """

    evento = {
        "action": "labeled",
        "label": {"name": "estado/aceita"},
        "sender": {"login": "lucascantarelli"},
        "issue": {"number": 1},
    }

    def _ambiente(self) -> estado.Ambiente:
        return estado.Ambiente(evento="issues", repo="dono/repo", token="token")

    def _executar(self, *eventos: Any) -> TransporteFalso:
        falso = TransporteFalso(Resposta(com_label("estado/proposta")), *eventos)
        with mock.patch.object(cliente.urllib.request, "urlopen", side_effect=falso.abrir):
            estado.executar(self._ambiente(), self.evento, github=falso.cliente())
        return falso

    def _puts(self, falso: TransporteFalso) -> list[str]:
        return [requisicao for requisicao in falso.requisicoes if requisicao.startswith("PUT")]

    def _conjuntos_enviados(self, falso: TransporteFalso) -> list[Any]:
        """O corpo de cada `PUT`, para provar que a repetição manda o mesmo conjunto final."""
        return [
            json.loads(corpo)
            for requisicao, corpo in zip(falso.requisicoes, falso.corpos, strict=True)
            if requisicao.startswith("PUT")
        ]

    def test_502_no_put_do_conjunto_de_labels_termina_a_transicao(self) -> None:
        falso = self._executar(falha(502), Resposta([]))

        self.assertEqual(falso.requisicoes[0], "GET https://api.github.com/repos/dono/repo/issues/1")
        self.assertEqual(len(falso.requisicoes), 3)
        self.assertEqual(len(self._puts(falso)), 2)
        self.assertEqual(self._conjuntos_enviados(falso), [{"labels": ["estado/aceita"]}] * 2)
        self.assertEqual(falso.esperas, [1.0])

    def test_429_com_retry_after_espera_o_pedido_e_termina_a_transicao(self) -> None:
        falso = self._executar(falha(429, retry_after="7"), Resposta([]))

        self.assertEqual(falso.esperas, [7.0])
        self.assertEqual(len(self._puts(falso)), 2)
        self.assertEqual(self._conjuntos_enviados(falso), [{"labels": ["estado/aceita"]}] * 2)

    def test_502_persistente_sobe_o_erro_com_o_ultimo_status(self) -> None:
        falso = TransporteFalso(Resposta(com_label("estado/proposta")), *[falha(502)] * cliente.TENTATIVAS)

        with mock.patch.object(cliente.urllib.request, "urlopen", side_effect=falso.abrir):
            with self.assertRaises(cliente.GitHubErro) as erro:
                estado.executar(self._ambiente(), self.evento, github=falso.cliente())

        self.assertEqual(erro.exception.status, 502)
        self.assertEqual(falso.esperas, [1.0, 2.0, 4.0])
        self.assertEqual(len(self._puts(falso)), cliente.TENTATIVAS)


if __name__ == "__main__":
    unittest.main()
