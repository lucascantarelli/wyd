"""Consulta ao banco de teste via psycopg (DSN `WYD_DB_TEST_URL`, Windows nativo)."""

from __future__ import annotations

import os
from pathlib import Path

from wyd_automacao.adaptadores.config.credenciais import CredenciaisAmbienteSistema

CHAVE_DSN = "WYD_DB_TEST_URL"


def obter_dsn(env_file: Path | None = None) -> str | None:
    """Le o DSN do ambiente ou do `.env` sem imprimir o valor."""
    direto = os.environ.get(CHAVE_DSN, "")
    if direto:
        return direto
    try:
        return CredenciaisAmbienteSistema(env_file=env_file).obter_chave(CHAVE_DSN)
    except OSError, RuntimeError, ValueError:
        return None


class BancoPostgres:
    """Implementa `Banco` com psycopg; erros de conexao/operacao viram None."""

    def __init__(
        self,
        *,
        dsn: str,
        connect_timeout: int = 5,
        statement_timeout_ms: int = 5000,
    ) -> None:
        self._dsn = dsn
        self._connect_timeout = connect_timeout
        self._statement_timeout_ms = statement_timeout_ms

    def consultar_texto(self, sql: str) -> str | None:
        try:
            import psycopg
        except ImportError:
            return None
        try:
            with (
                psycopg.connect(
                    self._dsn,
                    connect_timeout=self._connect_timeout,
                    options=f"-c statement_timeout={self._statement_timeout_ms}",
                ) as conexao,
                conexao.cursor() as cursor,
            ):
                cursor.execute(sql)
                linha = cursor.fetchone()
        except psycopg.Error:
            return None
        if linha is None or linha[0] is None:
            return None
        return str(linha[0]).strip()

    def executar(self, sql: str) -> int | None:
        try:
            import psycopg
        except ImportError:
            return None
        try:
            with (
                psycopg.connect(
                    self._dsn,
                    connect_timeout=self._connect_timeout,
                    options=f"-c statement_timeout={self._statement_timeout_ms}",
                ) as conexao,
                conexao.cursor() as cursor,
            ):
                cursor.execute(sql)
                afetadas = cursor.rowcount
        except psycopg.Error:
            return None
        return afetadas if afetadas >= 0 else None


def criar_banco_ambiente(env_file: Path | None = None) -> BancoPostgres | None:
    """Cria o adaptador quando `WYD_DB_TEST_URL` existe; senao devolve None."""
    dsn = obter_dsn(env_file)
    return BancoPostgres(dsn=dsn) if dsn else None
