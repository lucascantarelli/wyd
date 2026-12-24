from pathlib import Path
from typing import Any, cast

import pytest
from pydantic import ValidationError

from wyd_automacao.dominio.estado import (
    EstadoAtivo,
    EstadoCli,
    EstadoExecucao,
    interpretar_estado_cli,
    interpretar_estado_execucao,
)

FIXTURES = Path(__file__).resolve().parents[1] / "fixtures"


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


def test_estado_execucao_restart_do_fixture() -> None:
    texto = (FIXTURES / "estado-restart-ativa-20261223.json").read_text(encoding="utf-8")
    estado = interpretar_estado_execucao(texto)
    assert estado.status == "ativa"
    assert estado.inicio_utc == "2026-12-23T20:41:24Z"
    assert estado.operador == "Automacao Dev"
    assert estado.capture_root == "D:\\WYD\\automacoes\\sessoes"
    assert estado.peer_relay == "127.0.0.1:18290"
    assert estado.ctl_url == "http://127.0.0.1:18291"
    assert estado.log_relay.startswith("/") and estado.log_relay.endswith("relay-restart.log")
    assert estado.sessoes() == (
        type(estado.sessoes()[0])("A", "restart-auto-204124-a", "D:\\wyd-client\\client-a"),
    )


def test_estado_execucao_visibilidade_do_fixture() -> None:
    texto = (FIXTURES / "estado-visibilidade-ativa-20261223.json").read_text(encoding="utf-8")
    estado = interpretar_estado_execucao(texto)
    sessoes = estado.sessoes()
    assert [(s.nome, s.sessao, s.cliente_dir) for s in sessoes] == [
        ("A", "vis-auto-204124-a", "D:\\wyd-client\\client-a"),
        ("B", "vis-auto-204124-b", "D:\\wyd-client\\client-b"),
    ]


def test_estado_execucao_minimo_e_recusas() -> None:
    minimo = EstadoExecucao(inicio_utc="2026-12-23T20:41:24Z", capture_root="D:\\WYD")
    assert minimo.status == "ativa"
    assert minimo.sessoes() == ()
    with pytest.raises(ValidationError):
        EstadoExecucao(inicio_utc="2026-12-23T20:41:24", capture_root="D:\\WYD")
    with pytest.raises(ValidationError):
        EstadoExecucao(inicio_utc="2026-12-23T20:41:24Z", capture_root="")
    with pytest.raises(ValidationError):
        EstadoExecucao(inicio_utc="2026-12-23T20:41:24Z", capture_root="D:\\WYD", status="")
    with pytest.raises(ValidationError):
        EstadoExecucao.model_validate(
            {
                "inicio_utc": "2026-12-23T20:41:24Z",
                "capture_root": "D:\\WYD",
                "extra": 1,
            }
        )


def test_estado_cli_do_fixture() -> None:
    texto = (FIXTURES / "cli-state-20261221.json").read_text(encoding="utf-8")
    estado = interpretar_estado_cli(texto)
    assert estado.pid == 12345
    assert estado.session_id == "recusa-conta-001025"
    assert estado.listen == "127.0.0.1:8281"
    assert estado.capture.endswith("capture.wydcap")
    assert estado.client_sha256.startswith("04c9d2a1")
    assert estado.client_size == 2347008
    assert estado.peer_spawned is False
    assert estado.peer_pid == 0
    assert estado.adapter == "serverlist-7662"
    assert estado.serverlist_sha256_antes.startswith("d835aef9")
    assert estado.serverlist_sha256_depois == "0" * 64
    assert estado.sn_sha256_depois == "1" * 64


def test_estado_cli_minimo_e_peer_spawned() -> None:
    base = {
        "pid": 10,
        "session_id": "s1",
        "client_sha256": "b" * 64,
        "client_size": 0,
        "started_at_utc": "",
        "serverlist_sha256_antes": "",
        "sn_sha256_depois": "",
    }
    minimo = EstadoCli.model_validate(base)
    assert minimo.started_at_utc == ""
    assert minimo.peer_pid == 0
    spawn = EstadoCli.model_validate(
        {**base, "peer_spawned": True, "peer_pid": 77, "started_at_utc": "2026-12-23T20:41:24Z"}
    )
    assert spawn.peer_pid == 77
    with pytest.raises(ValidationError, match="peer_pid deve ser positivo"):
        EstadoCli.model_validate({**base, "peer_spawned": True, "peer_pid": 0})
    with pytest.raises(ValidationError, match="peer_pid deve ser zero"):
        EstadoCli.model_validate({**base, "peer_spawned": False, "peer_pid": 3})


@pytest.mark.parametrize(
    "campo, valor",
    [
        ("pid", 0),
        ("session_id", ""),
        ("session_id", " s1"),
        ("client_sha256", "xyz"),
        ("client_size", -1),
        ("serverlist_sha256_antes", "xyz"),
        ("started_at_utc", "2026-12-23T20:41:24"),
    ],
)
def test_estado_cli_recusa_campos_invalidos(campo: str, valor: object) -> None:
    base: dict[str, Any] = {
        "pid": 10,
        "session_id": "s1",
        "client_sha256": "b" * 64,
        "client_size": 0,
    }
    base[campo] = valor
    with pytest.raises(ValidationError):
        EstadoCli.model_validate(base)


def test_estados_aceitam_bom_do_powershell() -> None:
    execucao = (FIXTURES / "estado-restart-ativa-20261223.json").read_text(encoding="utf-8")
    cli = (FIXTURES / "cli-state-20261221.json").read_text(encoding="utf-8")
    assert interpretar_estado_execucao("\ufeff" + execucao) == interpretar_estado_execucao(execucao)
    assert interpretar_estado_cli("\ufeff" + cli) == interpretar_estado_cli(cli)


def test_estado_cli_recusa_campo_extra() -> None:
    base = {
        "pid": 10,
        "session_id": "s1",
        "client_sha256": "b" * 64,
        "client_size": 0,
        "extra": 1,
    }
    with pytest.raises(ValidationError):
        EstadoCli.model_validate(base)
