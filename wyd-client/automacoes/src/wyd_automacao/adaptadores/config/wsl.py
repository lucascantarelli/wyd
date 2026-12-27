"""Caminhos do WSL para o CLI no Windows (sem executar comandos no WSL)."""

from __future__ import annotations

import os
import re
from pathlib import Path

REPO_WSL_PADRAO = "/home/lucas/repositorios/wyd"
DISTRO_WSL_PADRAO = "archlinux"
_CAMINHO_WSL_VALIDO = re.compile(r"^/[A-Za-z0-9._/-]+$")


def caminho_wsl_valido(caminho: str) -> bool:
    """Aceita caminho absoluto do WSL sem `..` e so com caracteres seguros."""
    if not _CAMINHO_WSL_VALIDO.fullmatch(caminho):
        return False
    return ".." not in caminho.split("/")


def distro_wsl() -> str:
    """Distro usada para montar caminhos UNC; `WYD_WSL_DISTRO` sobrescreve."""
    return os.environ.get("WYD_WSL_DISTRO") or DISTRO_WSL_PADRAO


def caminho_unc_wsl(caminho: str) -> Path:
    """Converte `/home/...` para `\\\\wsl.localhost\\<distro>\\home\\...`."""
    if not caminho_wsl_valido(caminho):
        raise ValueError("caminho WSL invalido")
    return Path("\\\\wsl.localhost\\" + distro_wsl() + "\\" + caminho.replace("/", "\\"))
