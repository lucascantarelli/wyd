"""Testes do cliente da API do GitHub: repetição só onde repetir é seguro.

Nenhuma requisição sai daqui: `urlopen` é trocado por um falso que devolve a fila de respostas e
erros, e a espera é injetada (`dormir`), então o teste mede o backoff em vez de esperar por ele.
"""

from __future__ import annotations

import io
import json
import unittest
import urllib.error
from email.message import Message
from typing import Any
from unittest import mock

from wyd_ops import github


class Resposta:
    """Corpo JSON que se comporta como o objeto devolvido por `urlopen`."""

    def __init__(self, corpo: Any) -> None:
        self._corpo = json.dumps(corpo).encode()

    def read(self) -> bytes:
        return self._corpo

    def __enter__(self) -> Resposta:
        return self

    def __exit__(self, *_: object) -> bool:
        return False


def falha(codigo: int, retry_after: str | None = None) -> urllib.error.HTTPError:
    """Erro HTTP com o corpo que o GitHub devolve e, opcionalmente, o `Retry-After`."""
    cabecalhos = Message()
    if retry_after is not None:
        cabecalhos["Retry-After"] = retry_after
    return urllib.error.HTTPError(
        "https://api.github.com/x",
        codigo,
        "erro",
        cabecalhos,
        io.BytesIO(b'{"message":"transitorio"}'),
    )


class ClienteFalso:
    """Fila de eventos (resposta ou exceção); registra requisições e esperas pedidas."""

    def __init__(self, *eventos: Any) -> None:
        self.eventos = list(eventos)
        self.requisicoes: list[str] = []
        self.corpos: list[bytes | None] = []
        self.esperas: list[float] = []

    def abrir(self, requisicao: Any, timeout: float | None = None) -> Any:
        del timeout
        self.requisicoes.append(f"{requisicao.get_method()} {requisicao.full_url}")
        self.corpos.append(requisicao.data)
        evento = self.eventos.pop(0)
        if isinstance(evento, Exception):
            raise evento
        return evento

    def cliente(self, **kwargs: Any) -> github.GitHub:
        return github.GitHub("token", "https://api.github.com", dormir=self.esperas.append, **kwargs)

    def rodar(self, acao: Any) -> Any:
        with mock.patch.object(github.urllib.request, "urlopen", side_effect=self.abrir):
            return acao()


class LeituraTests(unittest.TestCase):
    def test_get_repete_apos_transitorio_e_devolve_o_corpo(self) -> None:
        falso = ClienteFalso(falha(502), Resposta({"ok": True}))

        self.assertEqual(falso.rodar(lambda: falso.cliente().get("/repos/a/b")), {"ok": True})
        self.assertEqual(len(falso.requisicoes), 2)
        self.assertEqual(falso.esperas, [1.0])

    def test_retry_after_em_segundos_manda_na_espera(self) -> None:
        falso = ClienteFalso(falha(429, retry_after="7"), Resposta({"ok": True}))

        falso.rodar(lambda: falso.cliente().get("/repos/a/b"))

        self.assertEqual(falso.esperas, [7.0])

    def test_erro_de_rede_repete_porque_a_requisicao_nao_chegou(self) -> None:
        falso = ClienteFalso(urllib.error.URLError("sem rota"), Resposta({"ok": True}))

        self.assertEqual(falso.rodar(lambda: falso.cliente().get("/repos/a/b")), {"ok": True})
        self.assertEqual(falso.esperas, [1.0])

    def test_quatro_nao_repete(self) -> None:
        falso = ClienteFalso(falha(404))

        with self.assertRaises(github.GitHubErro) as erro:
            falso.rodar(lambda: falso.cliente().get("/repos/a/b"))

        self.assertEqual(erro.exception.status, 404)
        self.assertEqual(len(falso.requisicoes), 1)
        self.assertEqual(falso.esperas, [])

    def test_esgotar_tentativas_sobe_o_ultimo_status(self) -> None:
        falso = ClienteFalso(falha(502), falha(502), falha(503), falha(502))

        with self.assertRaises(github.GitHubErro) as erro:
            falso.rodar(lambda: falso.cliente().get("/repos/a/b"))

        self.assertEqual(erro.exception.status, 502)
        self.assertEqual(len(falso.requisicoes), github.TENTATIVAS)
        self.assertEqual(falso.esperas, [1.0, 2.0, 4.0])

    def test_teto_limita_a_espera_mesmo_com_retry_after_maior(self) -> None:
        falso = ClienteFalso(falha(502), falha(502), falha(502), falha(502))

        with self.assertRaises(github.GitHubErro):
            falso.rodar(lambda: falso.cliente(espera=20).get("/repos/a/b"))

        self.assertEqual(falso.esperas, [20.0, github.ESPERA_MAXIMA, github.ESPERA_MAXIMA])


class EscritaTests(unittest.TestCase):
    def test_post_transitorio_nao_repete(self) -> None:
        falso = ClienteFalso(falha(502))

        with self.assertRaises(github.GitHubErro) as erro:
            falso.rodar(lambda: falso.cliente().post("/repos/a/b/issues/1/comments", {"body": "x"}))

        self.assertEqual(erro.exception.status, 502)
        self.assertEqual(len(falso.requisicoes), 1)
        self.assertEqual(falso.esperas, [])

    def test_put_comum_nao_repete(self) -> None:
        falso = ClienteFalso(falha(503))

        with self.assertRaises(github.GitHubErro):
            falso.rodar(lambda: falso.cliente().put("/repos/a/b/issues/1/labels", {"labels": []}))

        self.assertEqual(len(falso.requisicoes), 1)

    def test_put_do_conjunto_de_labels_repete_quando_declarado(self) -> None:
        falso = ClienteFalso(falha(503), Resposta([{"name": "estado/aceita"}]))

        corpo = {"labels": ["estado/aceita"]}
        resultado = falso.rodar(
            lambda: falso.cliente().put("/repos/a/b/issues/1/labels", corpo, idempotente=True)
        )

        self.assertEqual(resultado, [{"name": "estado/aceita"}])
        self.assertEqual(len(falso.requisicoes), 2)
        self.assertEqual(falso.esperas, [1.0])


if __name__ == "__main__":
    unittest.main()
