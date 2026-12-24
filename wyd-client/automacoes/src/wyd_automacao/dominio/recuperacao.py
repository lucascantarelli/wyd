"""Resultados tipados da recuperacao de estado ativo."""

from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True, slots=True)
class PidfileRelay:
    """Estado observado do arquivo de PID do relay."""

    caminho: str
    presente: bool
    pid: int | None
    vivo: bool


@dataclass(frozen=True, slots=True)
class ResultadoSessao:
    """Recuperacao de uma sessao/cliente do estado (`A`, `B`)."""

    nome: str
    sessao: str
    ok: bool
    arquivos_originais: bool


@dataclass(frozen=True, slots=True)
class ResultadoRecuperacaoEstado:
    """Resumo de `Invoke-WydRecuperacaoEstado` para imprimir e decidir o estado."""

    resultados: tuple[ResultadoSessao, ...]
    ok: bool
    processos_restantes: int
    relay_parado: bool
