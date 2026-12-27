"""Leitura do log do servidor local (arquivo local ou UNC do WSL, sem executar WSL)."""

from __future__ import annotations

import os
from pathlib import Path

from wyd_automacao.adaptadores.config.wsl import caminho_unc_wsl, caminho_wsl_valido

CAMINHO_PADRAO = "/tmp/wyd-server-1.log"  # noqa: S108 - contrato legado


class LogServidorSistema:
    """Implementa `Get-WydLogServidor`: le o arquivo direto, sem `wsl.exe`."""

    def __init__(self, *, caminho: str = CAMINHO_PADRAO) -> None:
        if caminho.startswith("/") and not caminho_wsl_valido(caminho):
            raise ValueError("caminho WSL do log invalido")
        self._caminho = caminho

    def caminho_arquivo(self) -> Path:
        """Caminho Windows efetivo; `/tmp/...` vira UNC do WSL quando roda no Windows."""
        if self._caminho.startswith("/") and os.name == "nt":
            return caminho_unc_wsl(self._caminho)
        return Path(self._caminho)

    def existe(self) -> bool:
        """Informa se o arquivo de log existe no caminho efetivo."""
        return self.caminho_arquivo().is_file()

    def linhas(self) -> tuple[str, ...]:
        """Devolve as linhas atuais do log, ou tupla vazia se ausente ou ilegivel."""
        arquivo = self.caminho_arquivo()
        if not arquivo.is_file():
            return ()
        try:
            texto = arquivo.read_text(encoding="utf-8", errors="replace")
        except OSError:
            return ()
        return tuple(linha.rstrip("\r") for linha in texto.splitlines())
