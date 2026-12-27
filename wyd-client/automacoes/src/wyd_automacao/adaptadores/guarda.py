"""Adaptador da guarda: processo Python separado que vigia o PID principal."""

from __future__ import annotations

import os
import subprocess
import sys
from pathlib import Path
from typing import Any

from wyd_automacao.adaptadores.config import ambiente

TIMEOUT_PARADA_S = 5.0


class GuardaSistema:
    """Implementa `Guarda` com um subprocesso `python -m wyd_automacao guarda vigiar`."""

    def __init__(self) -> None:
        self._processos: dict[str, subprocess.Popen[bytes]] = {}

    def _arquivos(self, session_id: str) -> tuple[Path, Path]:
        logs = ambiente.logs_root()
        return logs / f"{session_id}.guarda.parar", logs / f"{session_id}.guarda.log"

    def iniciar(
        self,
        *,
        session_id: str,
        capture_root: Path,
        client_dir: Path,
        bin_dir: Path,
    ) -> None:
        """Sobe a guarda oculta, sem herdar descritores padrao."""
        existente = self._processos.get(session_id)
        if existente is not None and existente.poll() is None:
            return
        parar, log_arquivo = self._arquivos(session_id)
        parar.parent.mkdir(parents=True, exist_ok=True)
        parar.unlink(missing_ok=True)
        comando = [
            sys.executable,
            "-m",
            "wyd_automacao",
            "guarda",
            "vigiar",
            "--pai",
            str(os.getpid()),
            "--sessao",
            session_id,
            "--capture-root",
            str(capture_root),
            "--client-dir",
            str(client_dir),
            "--bin-dir",
            str(bin_dir),
            "--parar",
            str(parar),
            "--log",
            str(log_arquivo),
        ]
        opcoes: dict[str, Any] = {
            "stdin": subprocess.DEVNULL,
            "stdout": subprocess.DEVNULL,
            "stderr": subprocess.DEVNULL,
            "close_fds": True,
        }
        if os.name == "nt":
            opcoes["creationflags"] = getattr(subprocess, "CREATE_NO_WINDOW", 0)
        else:
            opcoes["start_new_session"] = True
        self._processos[session_id] = subprocess.Popen(comando, **opcoes)  # noqa: S603

    def parar(self, session_id: str) -> None:
        """Sinaliza a parada limpa da guarda e espera o subprocesso sair."""
        processo = self._processos.pop(session_id, None)
        if processo is None:
            return
        parar, _log = self._arquivos(session_id)
        try:
            parar.parent.mkdir(parents=True, exist_ok=True)
            parar.write_text("parar\n", encoding="utf-8")
        except OSError:
            pass
        try:
            processo.wait(timeout=TIMEOUT_PARADA_S)
        except subprocess.TimeoutExpired:
            processo.terminate()
            try:
                processo.wait(timeout=TIMEOUT_PARADA_S)
            except subprocess.TimeoutExpired:
                processo.kill()
                processo.wait(timeout=TIMEOUT_PARADA_S)
        finally:
            parar.unlink(missing_ok=True)
