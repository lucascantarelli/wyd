"""Porta de rede para o pre-voo dos fluxos com canal real."""

from __future__ import annotations

from typing import Protocol


class Rede(Protocol):
    """Testes de TCP e HTTP usados antes de abrir os clientes."""

    def tcp_conecta(self, host: str, porta: int, timeout_ms: int = 700) -> bool: ...

    def http_pronto(self, url: str, timeout_s: float = 3.0) -> bool: ...
