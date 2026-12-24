"""Leitura do log do servidor local (WSL em `/tmp` ou arquivo local)."""

from __future__ import annotations

import os
import re
from collections.abc import Callable
from pathlib import Path

from wyd_automacao.adaptadores.config.wsl import executar_wsl_sh

CAMINHO_PADRAO = "/tmp/wyd-server-1.log"  # noqa: S108 - contrato legado
_CAMINHO_WSL_VALIDO = re.compile(r"^/[A-Za-z0-9._/-]+$")


class LogServidorSistema:
    """Implementa `Get-WydLogServidor`: le `/tmp/wyd-server-1.log` via WSL."""

    def __init__(
        self,
        *,
        caminho: str = CAMINHO_PADRAO,
        executar: Callable[[str], str] | None = None,
    ) -> None:
        if caminho.startswith("/") and not _CAMINHO_WSL_VALIDO.fullmatch(caminho):
            raise ValueError("caminho WSL do log invalido")
        self._caminho = caminho
        self._executar = executar or executar_wsl_sh

    def linhas(self) -> tuple[str, ...]:
        """Devolve as linhas atuais do log, ou tupla vazia se ausente."""
        if self._caminho.startswith("/") and os.name == "nt":
            texto = self._executar(f"test -f {self._caminho} && cat {self._caminho} || true")
        else:
            arquivo = Path(self._caminho)
            if not arquivo.is_file():
                return ()
            try:
                texto = arquivo.read_text(encoding="utf-8", errors="replace")
            except OSError:
                return ()
        return tuple(linha.rstrip("\r") for linha in texto.splitlines())
