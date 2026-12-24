"""Porta de relogio e espera (sem sleep fixo em dominio/teste)."""

from __future__ import annotations

from typing import Protocol


class Relogio(Protocol):
    """Espera e horario UTC da execucao."""

    def dormir(self, segundos: float) -> None: ...

    def agora_utc(self) -> str: ...
