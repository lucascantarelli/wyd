"""Trava exclusiva de execucao por arquivo (`flock` ou `msvcrt`)."""

from __future__ import annotations

import contextlib
import os
from pathlib import Path
from types import TracebackType


class TravaOcupadaError(RuntimeError):
    """Outra execucao ja segura a trava de execucao."""


class TravaArquivo:
    """Trava de SO: impede duas automacoes na mesma maquina."""

    def __init__(self, caminho: Path, conteudo: str = "") -> None:
        self.caminho = caminho
        self.conteudo = conteudo
        self._fd: int | None = None

    def _travar(self, fd: int) -> None:
        if os.name == "nt":
            import msvcrt

            try:
                msvcrt.locking(fd, msvcrt.LK_NBLCK, 1)  # type: ignore[attr-defined]
            except OSError as exc:
                raise TravaOcupadaError(f"trava ocupada: {self.caminho}") from exc
        else:
            import fcntl

            try:
                fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except OSError as exc:
                raise TravaOcupadaError(f"trava ocupada: {self.caminho}") from exc

    def _destravar(self, fd: int) -> None:
        if os.name == "nt":
            import msvcrt

            try:
                os.lseek(fd, 0, os.SEEK_SET)
                msvcrt.locking(fd, msvcrt.LK_UNLCK, 1)  # type: ignore[attr-defined]
            except OSError:
                return
        else:
            import fcntl

            try:
                fcntl.flock(fd, fcntl.LOCK_UN)
            except OSError:
                return

    def adquirir(self) -> None:
        self.caminho.parent.mkdir(parents=True, exist_ok=True)
        fd = os.open(self.caminho, os.O_RDWR | os.O_CREAT, 0o600)
        try:
            if os.name == "nt" and os.fstat(fd).st_size == 0:
                os.write(fd, b"\0")
                os.lseek(fd, 0, os.SEEK_SET)
            self._travar(fd)
            self._fd = fd
            os.ftruncate(fd, 0)
            os.lseek(fd, 0, os.SEEK_SET)
            if self.conteudo:
                os.write(fd, self.conteudo.encode("utf-8"))
        except BaseException:
            if self._fd != fd:
                os.close(fd)
            else:
                self.liberar()
            raise

    def liberar(self) -> None:
        fd = self._fd
        if fd is None:
            return
        self._fd = None
        try:
            with contextlib.suppress(OSError):
                os.ftruncate(fd, 0)
            self._destravar(fd)
        finally:
            os.close(fd)

    def __enter__(self) -> TravaArquivo:
        self.adquirir()
        return self

    def __exit__(
        self,
        exc_type: type[BaseException] | None,
        exc: BaseException | None,
        traceback: TracebackType | None,
    ) -> None:
        _ = (exc_type, exc, traceback)
        self.liberar()
