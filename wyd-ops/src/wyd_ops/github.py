"""Cliente mínimo da API do GitHub, compartilhado pelos comandos do CLI.

`GitHub` fala REST (`get`, `post`, `patch`, `put`) e GraphQL para o Project. Toda falha vira
`GitHubErro`, que carrega o status HTTP: quem chama precisa distinguir o `422` de "rótulo já existe"
de uma falha de verdade.

Repetição só existe onde repetir é seguro: `GET` e o `PUT` do conjunto de labels, que o chamador
declara com `idempotente=True`. Um `429`, `500`, `502`, `503` ou `504` transitório reexecuta com
espera exponencial (1 s, 2 s, 4 s…, teto de `ESPERA_MAXIMA`) e obedece `Retry-After` quando ele vem
em segundos. `POST`, `PATCH` e o `PUT` comum nunca repetem: um `502` pode significar "gravou e a
resposta se perdeu", e repetir duplicaria comentário, rótulo ou milestone. Falha de rede (`URLError`)
também repete, porque a requisição não chegou; esgotadas as tentativas, o último erro sobe como
`GitHubErro` com o status que o GitHub devolveu.
"""

from __future__ import annotations

import json
import time
import urllib.error
import urllib.request
from collections.abc import Callable, Mapping
from typing import Any

API = "https://api.github.com"
AGENTE = "wyd-ops"

#: Status em que a mesma requisição pode ser refeita sem mudar o resultado.
TRANSIENTES = frozenset({429, 500, 502, 503, 504})
#: Tentativas totais de uma chamada idempotente, contando a primeira.
TENTATIVAS = 4
ESPERA = 1.0
#: Teto de uma espera isolada, mesmo com `Retry-After` maior.
ESPERA_MAXIMA = 30.0


class GitHubErro(RuntimeError):
    """Falha da API; `status` é o código HTTP, ou `None` quando a requisição nem chegou."""

    def __init__(self, mensagem: str, status: int | None = None) -> None:
        super().__init__(mensagem)
        self.status = status


def _retry_after(cabecalhos: Mapping[str, str] | None) -> float | None:
    """Segundos pedidos pelo `Retry-After`; data HTTP ou valor inválido caem no backoff."""
    valor = cabecalhos.get("Retry-After") if cabecalhos else None
    if not valor:
        return None
    try:
        segundos = float(valor)
    except ValueError:
        return None
    return segundos if segundos >= 0 else None


class GitHub:
    """Fala com a API usando um token; não guarda estado além dele e da política de repetição."""

    def __init__(
        self,
        token: str,
        base: str = API,
        *,
        tentativas: int = TENTATIVAS,
        espera: float = ESPERA,
        dormir: Callable[[float], None] = time.sleep,
    ) -> None:
        self.token = token
        self.base = base
        self.tentativas = max(tentativas, 1)
        self.espera = espera
        self.dormir = dormir

    def _espera(self, indice: int, retry_after: float | None) -> float:
        """Espera exponencial da tentativa, com o piso que o GitHub pediu e o teto do cliente."""
        espera = self.espera * (2**indice)
        if retry_after is not None:
            espera = max(espera, retry_after)
        return min(espera, ESPERA_MAXIMA)

    def _enviar(
        self, requisicao: urllib.request.Request, descricao: str, *, idempotente: bool = False
    ) -> Any:
        """Executa a requisição e devolve o JSON; todo erro já sai como `GitHubErro`."""
        tentativa = 0
        while True:
            try:
                with urllib.request.urlopen(requisicao, timeout=30) as resposta:
                    texto = resposta.read().decode()
            except urllib.error.HTTPError as erro:
                if idempotente and erro.code in TRANSIENTES and tentativa + 1 < self.tentativas:
                    self.dormir(self._espera(tentativa, _retry_after(erro.headers)))
                    tentativa += 1
                    continue
                detalhe = erro.read().decode()[:300]
                raise GitHubErro(f"{descricao} → {erro.code}: {detalhe}", erro.code) from erro
            except urllib.error.URLError as erro:
                if idempotente and tentativa + 1 < self.tentativas:
                    self.dormir(self._espera(tentativa, None))
                    tentativa += 1
                    continue
                raise GitHubErro(f"{descricao} → {erro.reason}") from erro
            return json.loads(texto) if texto else None

    def _chamar(
        self,
        metodo: str,
        caminho: str,
        corpo: dict[str, Any] | None = None,
        *,
        idempotente: bool = False,
    ) -> Any:
        requisicao = urllib.request.Request(
            f"{self.base}{caminho}",
            data=json.dumps(corpo).encode() if corpo is not None else None,
            method=metodo,
            headers={
                "Accept": "application/vnd.github+json",
                "Authorization": f"Bearer {self.token}",
                "X-GitHub-Api-Version": "2022-11-28",
                "User-Agent": AGENTE,
                "Content-Type": "application/json",
            },
        )
        return self._enviar(requisicao, f"{metodo} {caminho}", idempotente=idempotente)

    def get(self, caminho: str) -> Any:
        return self._chamar("GET", caminho, idempotente=True)

    def post(self, caminho: str, corpo: dict[str, Any]) -> Any:
        return self._chamar("POST", caminho, corpo)

    def patch(self, caminho: str, corpo: dict[str, Any]) -> Any:
        return self._chamar("PATCH", caminho, corpo)

    def put(self, caminho: str, corpo: dict[str, Any], *, idempotente: bool = False) -> Any:
        """`PUT` só repete quando o chamador prova a idempotência — o do conjunto de labels prova."""
        return self._chamar("PUT", caminho, corpo, idempotente=idempotente)

    def graphql(self, consulta: str, variaveis: dict[str, Any]) -> dict[str, Any]:
        """GraphQL do Project: um erro de `payload.errors` também é falha, não dado vazio."""
        requisicao = urllib.request.Request(
            f"{self.base}/graphql",
            data=json.dumps({"query": consulta, "variables": variaveis}).encode(),
            method="POST",
            headers={
                "Authorization": f"Bearer {self.token}",
                "Content-Type": "application/json",
                "User-Agent": AGENTE,
            },
        )
        payload = self._enviar(requisicao, "GraphQL") or {}
        if payload.get("errors"):
            raise GitHubErro(f"GraphQL: {payload['errors']}")
        return payload.get("data") or {}
