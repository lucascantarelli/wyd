"""Testes do adaptador psycopg do banco de teste."""

from __future__ import annotations

import sys
import types

import pytest

from wyd_automacao.adaptadores.banco import BancoPostgres

_SQL = "update game.character set deleted_at = now() where name='AutoTeste' and deleted_at is null"


class _PsycopgError(Exception):
    pass


class _CursorFalso:
    def __init__(self, *, rowcount: int = 1, erro: Exception | None = None) -> None:
        self.rowcount = -1
        self._rowcount = rowcount
        self._erro = erro
        self.sqls: list[str] = []

    def __enter__(self) -> _CursorFalso:
        return self

    def __exit__(self, *_args: object) -> None:
        return None

    def execute(self, sql: str) -> None:
        self.sqls.append(sql)
        if self._erro is not None:
            raise self._erro
        self.rowcount = self._rowcount


class _ConexaoFalsa:
    def __init__(self, cursor: _CursorFalso, *, erro_commit: Exception | None = None) -> None:
        self._cursor = cursor
        self._erro_commit = erro_commit
        self.commits = 0
        self.rollbacks = 0

    def __enter__(self) -> _ConexaoFalsa:
        return self

    def __exit__(self, exc_type: object, exc_val: object, exc_tb: object) -> None:
        _ = (exc_val, exc_tb)
        if exc_type is not None:
            self.rollbacks += 1
            return
        if self._erro_commit is not None:
            raise self._erro_commit
        self.commit()

    def cursor(self) -> _CursorFalso:
        return self._cursor

    def commit(self) -> None:
        self.commits += 1


def _instalar_psycopg(
    monkeypatch: pytest.MonkeyPatch,
    *,
    conexao: _ConexaoFalsa | None = None,
    erro_conexao: Exception | None = None,
) -> list[tuple[str, dict[str, object]]]:
    chamadas: list[tuple[str, dict[str, object]]] = []
    modulo = types.ModuleType("psycopg")

    def conectar(dsn: str, **kwargs: object) -> _ConexaoFalsa:
        chamadas.append((dsn, kwargs))
        if erro_conexao is not None:
            raise erro_conexao
        assert conexao is not None
        return conexao

    modulo.Error = _PsycopgError  # type: ignore[attr-defined]
    modulo.connect = conectar  # type: ignore[attr-defined]
    monkeypatch.setitem(sys.modules, "psycopg", modulo)
    return chamadas


@pytest.mark.parametrize(("rowcount", "esperado"), [(0, 0), (3, 3), (-1, None)])
def test_executar_faz_commit_e_devolve_linhas_afetadas(
    monkeypatch: pytest.MonkeyPatch, rowcount: int, esperado: int | None
) -> None:
    cursor = _CursorFalso(rowcount=rowcount)
    conexao = _ConexaoFalsa(cursor)
    chamadas = _instalar_psycopg(monkeypatch, conexao=conexao)

    assert BancoPostgres(dsn="postgresql://banco-teste").executar(_SQL) == esperado
    assert cursor.sqls == [_SQL]
    assert conexao.commits == 1
    assert conexao.rollbacks == 0
    assert chamadas == [
        (
            "postgresql://banco-teste",
            {"connect_timeout": 5, "options": "-c statement_timeout=5000"},
        )
    ]


def test_executar_erro_de_conexao_devolve_none(monkeypatch: pytest.MonkeyPatch) -> None:
    chamadas = _instalar_psycopg(monkeypatch, erro_conexao=_PsycopgError("falha"))

    assert BancoPostgres(dsn="postgresql://banco-teste").executar(_SQL) is None
    assert len(chamadas) == 1


def test_executar_erro_no_execute_nao_confirma(monkeypatch: pytest.MonkeyPatch) -> None:
    cursor = _CursorFalso(erro=_PsycopgError("falha"))
    conexao = _ConexaoFalsa(cursor)
    _instalar_psycopg(monkeypatch, conexao=conexao)

    assert BancoPostgres(dsn="postgresql://banco-teste").executar(_SQL) is None
    assert cursor.sqls == [_SQL]
    assert conexao.commits == 0
    assert conexao.rollbacks == 1


def test_executar_erro_no_commit_devolve_none(monkeypatch: pytest.MonkeyPatch) -> None:
    cursor = _CursorFalso(rowcount=1)
    conexao = _ConexaoFalsa(cursor, erro_commit=_PsycopgError("falha no commit"))
    _instalar_psycopg(monkeypatch, conexao=conexao)

    assert BancoPostgres(dsn="postgresql://banco-teste").executar(_SQL) is None
    assert cursor.sqls == [_SQL]


def test_executar_sem_psycopg_devolve_none(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setitem(sys.modules, "psycopg", None)

    assert BancoPostgres(dsn="postgresql://banco-teste").executar(_SQL) is None
