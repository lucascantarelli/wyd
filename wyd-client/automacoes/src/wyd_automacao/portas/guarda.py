"""Porta da guarda que vigia o processo principal da automacao."""

from __future__ import annotations

from pathlib import Path
from typing import Protocol


class Guarda(Protocol):
    """Inicia e pede a parada limpa do processo de guarda."""

    def iniciar(
        self,
        *,
        session_id: str,
        capture_root: Path,
        client_dir: Path,
        bin_dir: Path,
    ) -> None: ...

    def parar(self, session_id: str) -> None: ...
