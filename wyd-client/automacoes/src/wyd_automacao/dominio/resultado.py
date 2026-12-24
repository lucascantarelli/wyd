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


def _nome_evidencia(caminho: str) -> str:
    """Extrai o ultimo componente do caminho, como `Split-Path -Leaf`."""
    partes = [parte for parte in caminho.replace("\\", "/").split("/") if parte]
    return partes[-1] if partes else caminho


@dataclass(frozen=True, slots=True)
class ResultadoTeste:
    """Linha de resultado com os mesmos campos do relatorio legado."""

    id: str
    nome: str
    esperado: str
    observado: str
    status: StatusTeste
    evidencia: str = ""

    def __post_init__(self) -> None:
        if not self.id.strip():
            raise ValueError("id nao pode ser vazio")
        if not self.nome.strip():
            raise ValueError("nome nao pode ser vazio")

    @property
    def evidencia_nome(self) -> str:
        return _nome_evidencia(self.evidencia) if self.evidencia else ""

    @classmethod
    def falha(cls, id_teste: str, nome: str, detalhe: str) -> ResultadoTeste:
        """Cria uma linha de falha por erro de execucao."""
        return cls(id_teste, nome, "execucao sem erro", detalhe, StatusTeste.FALHOU)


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
