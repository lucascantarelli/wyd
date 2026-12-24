"""Credenciais do login lidas do ambiente ou do `.env` via WSL, em memoria."""

from __future__ import annotations

import os
import re
from collections.abc import Callable

from wyd_automacao.adaptadores.config.wsl import REPO_WSL_PADRAO, executar_wsl_sh
from wyd_automacao.dominio.login import Credenciais

_CHAVE_VALIDA = re.compile(r"^[A-Za-z0-9_]+$")
_CAMINHO_VALIDO = re.compile(r"^/[A-Za-z0-9._/-]+$")


class CredenciaisAmbienteSistema:
    """Implementa `Read-WydEnvKey`/`Get-WydCredenciais` sem imprimir valores."""

    def __init__(
        self,
        *,
        repo_wsl: str = REPO_WSL_PADRAO,
        executar: Callable[[str], str] | None = None,
    ) -> None:
        self._repo_wsl = repo_wsl
        self._executar = executar or executar_wsl_sh

    def _ler_chave(self, chave: str) -> str:
        if not _CHAVE_VALIDA.fullmatch(chave):
            raise ValueError("chave de ambiente invalida")
        valor = os.environ.get(chave, "")
        if valor:
            return valor
        env_linux = self._repo_wsl.rstrip("/") + "/.env"
        if not _CAMINHO_VALIDO.fullmatch(env_linux):
            raise ValueError("caminho do .env invalido")
        comando = (
            f"grep -E '^(export )?{chave}=' '{env_linux}' | tail -n 1 | cut -d= -f2- | tr -d '\\r'"
        )
        saida = self._executar(comando).strip("\r\n")
        if not saida:
            raise RuntimeError(f"chave ausente no .env: {chave}")
        if len(saida) >= 2 and saida[0] == saida[-1] and saida[0] in "\"'":
            saida = saida[1:-1]
        return saida

    def obter(self) -> Credenciais:
        """Le usuario, senha e PIN do login de teste."""
        return Credenciais(
            usuario=self._ler_chave("WYD_SERVER_LOGIN_USER"),
            senha=self._ler_chave("WYD_SERVER_LOGIN_PASSWORD"),
            pin=self._ler_chave("WYD_SERVER_LOGIN_PIN"),
        )
