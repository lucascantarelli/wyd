"""Estado ativo de uma execucao da automacao (snapshot para recuperacao)."""

from __future__ import annotations

from pydantic import BaseModel, ConfigDict, Field, field_validator


class EstadoAtivo(BaseModel):
    """Snapshot validado de uma execucao em andamento.

    O estado e gravado de forma atomica fora do repositorio e serve apenas para
    recuperar/limpar os recursos criados por esta execucao; nao e fonte de verdade
    de jogo nem diario de eventos.
    """

    model_config = ConfigDict(extra="forbid", frozen=True)

    versao: int = Field(default=1, ge=1)
    sessao: str = Field(min_length=1)
    run_id: str = Field(min_length=1)
    pids: tuple[int, ...] = ()
    relay_pid: int | None = Field(default=None, ge=1)
    arquivos: tuple[str, ...] = ()

    @field_validator("sessao", "run_id")
    @classmethod
    def sem_espacos_nas_bordas(cls, valor: str) -> str:
        if valor != valor.strip():
            raise ValueError("campo nao pode ter espacos nas bordas")
        return valor

    @field_validator("pids")
    @classmethod
    def pids_positivos(cls, valores: tuple[int, ...]) -> tuple[int, ...]:
        if any(pid <= 0 for pid in valores):
            raise ValueError("pid deve ser positivo")
        return valores
