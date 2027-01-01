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
        listen: str | None = None,
        peer: str | None = None,
        dois_canais: bool = False,
        canal2_host: str = "",
        sem_cliente_secs: int = 600,
        max_sessao_secs: int = 1800,
        ocioso_secs: int = 300,
        espera_ready_s: float | None = None,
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
