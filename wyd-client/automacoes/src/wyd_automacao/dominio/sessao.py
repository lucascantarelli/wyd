"""Tipos de dominio da sessao de captura iniciada pela CLI `wyd-captura`."""

from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True, slots=True)
class SessaoCaptura:
    """Dados da sessao de captura ativa (caminhos como texto, sem I/O)."""

    session_id: str
    session_dir: str
    capture_root: str
    listen: str = ""
    control: str = ""
