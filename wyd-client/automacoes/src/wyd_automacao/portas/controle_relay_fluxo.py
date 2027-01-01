"""Porta do controle HTTP do relay de Restart usada pelos fluxos (status/kill)."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Protocol


@dataclass(frozen=True, slots=True)
class ResultadoControleRelay:
    """Resposta do controle HTTP do relay."""

    ok: bool
    connection: bool = False
    conteudo: str = ""
    erro: str = ""


class ControleRelayFluxo(Protocol):
    """Consulta `/status` e injeta a morte letal em `/kill`."""

    def status(self) -> ResultadoControleRelay: ...

    def kill(self, client_id: int, dano: int = 999999) -> ResultadoControleRelay: ...

    def applybonus(self, detail: int, target_id: int, client_id: int) -> ResultadoControleRelay: ...
