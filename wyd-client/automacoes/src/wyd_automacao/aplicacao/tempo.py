"""Envoltorio de relogio que acumula o tempo dormido (prazos testaveis)."""

from __future__ import annotations

from wyd_automacao.portas.relogio import Relogio


class RelogioMedido:
    """Implementa `Relogio` e soma cada espera para controlar prazos."""

    def __init__(self, relogio: Relogio) -> None:
        self._relogio = relogio
        self._decorrido = 0.0

    @property
    def decorrido(self) -> float:
        return self._decorrido

    def dormir(self, segundos: float) -> None:
        self._relogio.dormir(segundos)
        self._decorrido += segundos

    def agora_utc(self) -> str:
        return self._relogio.agora_utc()
