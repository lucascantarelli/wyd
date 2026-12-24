"""Acesso ao WSL para ler `.env` e logs do servidor sem expor segredos."""

from __future__ import annotations

import os
import shutil
import subprocess

REPO_WSL_PADRAO = "/home/lucas/repositorios/wyd"


def executar_wsl_sh(comando: str, *, timeout: float = 10.0) -> str:
    """Executa `sh -lc` no WSL (a partir do Windows) e devolve o stdout."""
    if os.name != "nt":
        return ""
    executavel = shutil.which("wsl.exe")
    if executavel is None:
        return ""
    try:
        resultado = subprocess.run(  # noqa: S603
            [executavel, "-e", "sh", "-lc", comando],
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=timeout,
            check=False,
        )
    except subprocess.TimeoutExpired, OSError:
        return ""
    if resultado.returncode != 0:
        return ""
    return resultado.stdout
