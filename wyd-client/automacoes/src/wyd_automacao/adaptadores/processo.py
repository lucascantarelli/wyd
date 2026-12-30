"""Adaptador de processos: `/proc` no POSIX e `tasklist`/`taskkill` no Windows."""

from __future__ import annotations

import csv
import io
import os
import signal
import subprocess
from collections.abc import Mapping
from pathlib import Path


def _nome_de_cmdline(cmdline: bytes) -> str:
    if not cmdline:
        return ""
    primeiro = cmdline.split(b"\0", 1)[0].decode(errors="replace").strip()
    nome = Path(primeiro).name
    if nome.lower().endswith(".exe"):
        nome = nome[:-4]
    return nome


class ProcessosSistema:
    """Consulta e encerramento de processos reais do sistema operacional."""

    @property
    def _windows(self) -> bool:
        return os.name == "nt"

    def iniciar(
        self,
        executavel: Path,
        diretorio: Path,
        *,
        ambiente: Mapping[str, str] | None = None,
    ) -> int:
        """Inicia um executavel sem shell e devolve o PID."""
        if not executavel.is_file():
            raise FileNotFoundError(f"executavel nao encontrado: {executavel}")
        env: dict[str, str] | None = None
        if ambiente:
            env = os.environ.copy()
            env.update(ambiente)
        processo = subprocess.Popen(  # noqa: S603
            [str(executavel)],
            cwd=str(diretorio),
            close_fds=True,
            env=env,
        )
        return processo.pid

    def _executar(self, comando: list[str]) -> str:
        try:
            resultado = subprocess.run(  # noqa: S603
                comando,
                capture_output=True,
                text=True,
                check=False,
                encoding="utf-8",
                errors="replace",
            )
        except OSError:
            return ""
        return resultado.stdout

    def _tasklist(
        self,
        *,
        filtro_pid: int | None = None,
        filtro_imagem: str | None = None,
    ) -> list[tuple[str, str]]:
        comando = ["tasklist", "/FO", "CSV", "/NH"]
        if filtro_pid is not None:
            comando += ["/FI", f"PID eq {filtro_pid}"]
        elif filtro_imagem is not None:
            imagem = (
                filtro_imagem if filtro_imagem.lower().endswith(".exe") else f"{filtro_imagem}.exe"
            )
            comando += ["/FI", f"IMAGENAME eq {imagem}"]
        saida = self._executar(comando)
        linhas: list[tuple[str, str]] = []
        for linha in csv.reader(io.StringIO(saida)):
            if len(linha) >= 2 and linha[1].isdigit():
                linhas.append((Path(linha[0]).stem, linha[1]))
        return linhas

    def vivo(self, pid: int) -> bool:
        if pid <= 0:
            return False
        if self._windows:
            return bool(self._tasklist(filtro_pid=pid))
        proc = Path(f"/proc/{pid}")
        if proc.exists():
            try:
                stat = (proc / "stat").read_text(encoding="utf-8", errors="replace")
                estado = stat.rsplit(")", 1)[1].split()[0]
                if estado == "Z":
                    return False
            except OSError, IndexError:
                pass
            return True
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            return False
        except PermissionError:
            return True
        return True

    def nome(self, pid: int) -> str | None:
        if pid <= 0:
            return None
        if self._windows:
            linhas = self._tasklist(filtro_pid=pid)
            return linhas[0][0] if linhas else None
        try:
            cmdline = Path(f"/proc/{pid}/cmdline").read_bytes()
        except OSError:
            try:
                return Path(f"/proc/{pid}/comm").read_text(encoding="utf-8").strip() or None
            except OSError:
                return None
        nome = _nome_de_cmdline(cmdline)
        return nome or None

    def argumentos(self, pid: int) -> str | None:
        if pid <= 0 or self._windows:
            return None
        try:
            bruto = Path(f"/proc/{pid}/cmdline").read_bytes()
        except OSError:
            return None
        if not bruto:
            return None
        return bruto.replace(b"\0", b" ").decode(errors="replace").strip()

    def pids_por_nome(self, nome: str) -> tuple[int, ...]:
        alvo = nome.lower().removesuffix(".exe")
        if self._windows:
            linhas = self._tasklist(filtro_imagem=nome)
            return tuple(sorted(int(linha[1]) for linha in linhas))
        base = Path("/proc")
        if not base.is_dir():
            return ()
        achados: list[int] = []
        try:
            entradas = list(base.iterdir())
        except OSError:
            return ()
        for entrada in entradas:
            if not entrada.name.isdigit():
                continue
            try:
                cmdline = (entrada / "cmdline").read_bytes()
            except OSError:
                continue
            if _nome_de_cmdline(cmdline).lower() == alvo:
                achados.append(int(entrada.name))
        return tuple(sorted(achados))

    def encerrar(self, pid: int) -> None:
        if pid <= 0:
            return
        if self._windows:
            self._executar(["taskkill", "/PID", str(pid), "/T", "/F"])
            return
        try:
            os.kill(pid, signal.SIGTERM)
        except ProcessLookupError, PermissionError, OSError:
            return

    def encerrar_sem_arvore(self, pid: int) -> None:
        if pid <= 0:
            return
        if self._windows:
            self._executar(["taskkill", "/PID", str(pid), "/F"])
            return
        try:
            os.kill(pid, signal.SIGTERM)
        except ProcessLookupError, PermissionError, OSError:
            return

    def encerrar_por_nome(self, nome: str) -> None:
        for pid in self.pids_por_nome(nome):
            self.encerrar(pid)
