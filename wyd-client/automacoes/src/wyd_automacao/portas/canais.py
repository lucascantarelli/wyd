"""Porta de consulta ao JSON da lista de canais do portal."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Protocol


@dataclass(frozen=True, slots=True)
class RespostaPortal:
    """JSON recebido e URL que respondeu de fato."""

    dados: dict[str, object]
    url_final: str


class PortalCanais(Protocol):
    """Cliente HTTP minimo da rota `/api/canais`."""

    def obter(self, url: str, timeout_s: float = 5.0) -> RespostaPortal: ...
