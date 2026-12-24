"""Porta da CLI externa `wyd-captura` usada na sessao e na recuperacao."""

from __future__ import annotations

from pathlib import Path
from typing import Protocol

from wyd_automacao.dominio.sessao import SessaoCaptura


class Captura(Protocol):
    """Comandos da CLI de captura chamados pela aplicacao."""

    def iniciar(
        self,
        *,
        session_id: str,
        scenario: str,
        client_dir: Path,
        capture_root: Path,
        bin_dir: Path,
        logs_dir: Path,
        operator: str = "Automacao Dev",
    ) -> SessaoCaptura: ...

    def marcar(self, sessao: SessaoCaptura, nome: str, *, bin_dir: Path) -> None: ...

    def parar(
        self,
        executavel: Path,
        capture_root: Path,
        sessao: str,
        timeout_segundos: float,
    ) -> int: ...

    def verificar(
        self,
        executavel: Path,
        capture_root: Path,
        sessao: str,
        timeout_segundos: float,
    ) -> int: ...

    def restaurar(
        self,
        executavel: Path,
        capture_root: Path,
        sessao: str,
        timeout_segundos: float,
    ) -> int: ...

    def finalizar_inicio(self, sessao: SessaoCaptura) -> None: ...
