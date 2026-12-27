"""Credenciais do login lidas do ambiente ou de um `.env`, uma vez, em memoria."""

from __future__ import annotations

import json
import os
import re
from collections.abc import Mapping
from pathlib import Path

from wyd_automacao.adaptadores.config.wsl import (
    REPO_WSL_PADRAO,
    caminho_unc_wsl,
    caminho_wsl_valido,
)
from wyd_automacao.dominio.login import Credenciais

_CHAVE_VALIDA = re.compile(r"^[A-Za-z0-9_]+$")
_CHAVES = ("WYD_SERVER_LOGIN_USER", "WYD_SERVER_LOGIN_PASSWORD", "WYD_SERVER_LOGIN_PIN")


def interpretar_env(texto: str) -> dict[str, str]:
    """Le pares `CHAVE=valor` de um `.env` sem expandir variaveis nem imprimir valores."""
    valores: dict[str, str] = {}
    for bruta in texto.splitlines():
        linha = bruta.lstrip("\ufeff").strip()
        if not linha or linha.startswith("#"):
            continue
        if linha.startswith("export "):
            linha = linha[len("export ") :].lstrip()
        chave, separador, valor = linha.partition("=")
        if not separador:
            continue
        chave = chave.strip()
        valor = valor.strip()
        if len(valor) >= 2 and valor[0] == valor[-1] and valor[0] in "\"'":
            valor = valor[1:-1]
        if chave:
            valores[chave] = valor
    return valores


class CredenciaisAmbienteSistema:
    """Implementa `Read-WydEnvKey`/`Get-WydCredenciais` sem imprimir valores."""

    def __init__(
        self,
        *,
        env_file: Path | None = None,
        repo_wsl: str = REPO_WSL_PADRAO,
    ) -> None:
        self._env_file = env_file
        self._repo_wsl = repo_wsl
        self._arquivo: Mapping[str, str] | None = None

    def _caminho_env(self) -> Path:
        if self._env_file is not None:
            return self._env_file
        override = os.environ.get("WYD_ENV_FILE")
        if override:
            return Path(override)
        repo = self._repo_wsl.rstrip("/")
        if not caminho_wsl_valido(repo):
            raise ValueError("caminho do .env invalido")
        env_wsl = repo + "/.env"
        if os.name == "nt":
            return caminho_unc_wsl(env_wsl)
        return Path(env_wsl)

    def _ler_arquivo(self) -> Mapping[str, str]:
        if self._arquivo is None:
            caminho = self._caminho_env()
            try:
                texto = caminho.read_text(encoding="utf-8", errors="replace")
            except OSError as exc:
                raise RuntimeError(f"arquivo .env ilegivel: {caminho}") from exc
            self._arquivo = interpretar_env(texto)
        return self._arquivo

    def obter_chave(self, chave: str) -> str:
        """Le uma chave do ambiente ou do `.env` sem imprimir o valor."""
        if not _CHAVE_VALIDA.fullmatch(chave):
            raise ValueError("chave de ambiente invalida")
        valor = os.environ.get(chave, "")
        if valor:
            return valor
        valores = self._ler_arquivo()
        if valores.get(chave):
            return valores[chave]
        raise RuntimeError(f"chave ausente no .env: {chave}")

    def obter(self) -> Credenciais:
        """Le usuario, senha e PIN do login de teste (ambiente primeiro, depois o `.env`)."""
        return Credenciais(
            usuario=self.obter_chave(_CHAVES[0]),
            senha=self.obter_chave(_CHAVES[1]),
            pin=self.obter_chave(_CHAVES[2]),
        )


def _primeira_conta(bruto: str) -> str:
    try:
        parsed: object = json.loads(bruto)
    except ValueError:
        parsed = None
    if isinstance(parsed, list) and parsed:
        return str(parsed[0])
    if isinstance(parsed, str):
        return parsed
    contas = [item for item in re.split(r"[,;\s]+", bruto) if item]
    return contas[0] if contas else ""


class CredenciaisAdminSistema(CredenciaisAmbienteSistema):
    """Le as credenciais do cliente B (`Get-CredenciaisClienteB`)."""

    def obter_b(self) -> Credenciais:
        """Primeira conta de `WYD_ADMIN_ACCOUNTS` com senha e PIN proprios."""
        usuario = _primeira_conta(self.obter_chave("WYD_ADMIN_ACCOUNTS"))
        if not usuario:
            raise RuntimeError("WYD_ADMIN_ACCOUNTS vazio no .env")
        return Credenciais(
            usuario=usuario,
            senha=self.obter_chave("WYD_ADMIN_ACCOUNTS_PASSWORD"),
            pin=self.obter_chave("WYD_ADMIN_ACCOUNTS_PIN"),
        )
