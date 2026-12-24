"""Resultado tipado de um caso de teste da automacao."""

from __future__ import annotations

from collections.abc import Iterable
from dataclasses import dataclass
from enum import StrEnum


class StatusTeste(StrEnum):
    """Estados de um caso nos relatorios de login/restart/visibilidade."""

    PASSOU = "PASS"
    FALHOU = "FALHA"
    LIMITE = "LIMITE"
    BLOQUEADO = "BLOQUEADO"
    NAO_EXECUTADO = "NAO_EXECUTADO"


@dataclass(frozen=True, slots=True)
class ResultadoTeste:
    """Um caso executado ou nao executado, com motivo curto e sem segredo."""

    caso: str
    status: StatusTeste
    detalhe: str = ""

    def __post_init__(self) -> None:
        if not self.caso.strip():
            raise ValueError("caso nao pode ser vazio")
        if self.status is StatusTeste.NAO_EXECUTADO and not self.detalhe.strip():
            raise ValueError("NAO_EXECUTADO exige detalhe")


@dataclass(frozen=True, slots=True)
class ResumoResultados:
    """Contagem por estado, usada em relatorio e codigo de saida."""

    passou: int = 0
    falhou: int = 0
    limite: int = 0
    bloqueado: int = 0
    nao_executado: int = 0

    @property
    def total(self) -> int:
        return self.passou + self.falhou + self.limite + self.bloqueado + self.nao_executado

    @property
    def exit_code(self) -> int:
        if self.falhou:
            return 1
        if self.bloqueado:
            return 3
        return 0

    @classmethod
    def de_resultados(cls, resultados: Iterable[ResultadoTeste]) -> ResumoResultados:
        contagem = {status: 0 for status in StatusTeste}
        for resultado in resultados:
            contagem[resultado.status] += 1
        return cls(
            passou=contagem[StatusTeste.PASSOU],
            falhou=contagem[StatusTeste.FALHOU],
            limite=contagem[StatusTeste.LIMITE],
            bloqueado=contagem[StatusTeste.BLOQUEADO],
            nao_executado=contagem[StatusTeste.NAO_EXECUTADO],
        )
