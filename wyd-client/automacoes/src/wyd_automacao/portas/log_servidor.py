"""Porta de leitura do log do servidor local (canal 1)."""

from __future__ import annotations

from typing import Protocol


class LogServidor(Protocol):
    """Le as linhas atuais do log do servidor, como `Get-WydLogServidor`."""

    def linhas(self) -> tuple[str, ...]: ...

    def existe(self) -> bool: ...
