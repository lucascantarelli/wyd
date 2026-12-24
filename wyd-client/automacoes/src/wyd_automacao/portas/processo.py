"""Porta de processos do sistema operacional."""

from __future__ import annotations

from pathlib import Path
from typing import Protocol


class Processos(Protocol):
    """Consulta, inicio e encerramento de processos por PID ou nome."""

    def iniciar(self, executavel: Path, diretorio: Path) -> int: ...

    def vivo(self, pid: int) -> bool: ...

    def nome(self, pid: int) -> str | None: ...

    def argumentos(self, pid: int) -> str | None: ...

    def pids_por_nome(self, nome: str) -> tuple[int, ...]: ...

    def encerrar(self, pid: int) -> None: ...

    def encerrar_por_nome(self, nome: str) -> None: ...
