from typing import Any, cast

import pytest
from pydantic import ValidationError

from wyd_automacao.dominio.estado import EstadoAtivo


def test_estado_valido_e_imutavel() -> None:
    estado = EstadoAtivo(
        sessao="recusa-conta-001025",
        run_id="run-1",
        pids=(10, 20),
        relay_pid=30,
        arquivos=("serverlist.bin",),
    )
    assert estado.versao == 1
    assert estado.pids == (10, 20)
    with pytest.raises(ValidationError):
        cast(Any, estado).sessao = "outra"


def test_estado_recusa_campos_invalidos() -> None:
    with pytest.raises(ValidationError):
        EstadoAtivo(sessao="x", run_id="r", pids=(0,))
    with pytest.raises(ValidationError):
        EstadoAtivo(sessao=" x", run_id="r")
    with pytest.raises(ValidationError):
        EstadoAtivo(sessao="x", run_id="r", relay_pid=0)
    with pytest.raises(ValidationError):
        EstadoAtivo.model_validate({"sessao": "x", "run_id": "r", "extra": 1})
