"""Porta de consulta e parada do relay de Restart."""

from __future__ import annotations

from pathlib import Path
from typing import Protocol

from wyd_automacao.dominio.recuperacao import PidfileRelay


class ControleRelay(Protocol):
    """Consulta o pidfile e para o relay no ambiente onde ele roda."""

    def consultar_pidfile(self, pidfile: Path) -> PidfileRelay: ...

    def parar(self, pidfile: Path) -> bool: ...
