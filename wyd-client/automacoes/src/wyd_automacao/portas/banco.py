"""Porta de consulta ao banco de teste para os casos CRI-04/CRI-05."""

from __future__ import annotations

from typing import Protocol


class Banco(Protocol):
    """Consulta e executa a limpeza do banco de teste para CRI-04/CRI-05."""

    def consultar_texto(self, sql: str) -> str | None: ...

    def executar(self, sql: str) -> int | None: ...
