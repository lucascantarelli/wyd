"""Comandos `relay servir` e `relay status` do relay de Restart."""

from __future__ import annotations

import asyncio
import json
import os
from pathlib import Path
from typing import Annotated

import typer

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.adaptadores.config import ambiente
from wyd_automacao.adaptadores.processo import ProcessosSistema
from wyd_automacao.adaptadores.relay import (
    ServidorRelay,
    carregar_tabela_chaves,
    consultar_status_relay,
)
from wyd_automacao.adaptadores.relay_sistema import ControleRelaySistema
from wyd_automacao.adaptadores.relogio import RelogioSistema
from wyd_automacao.aplicacao.relay import (
    escrever_pidfile,
    remover_pidfile,
    verificar_pidfile,
)

app = typer.Typer(
    name="relay",
    help="Relay dev-only de Restart (ECAP -> canal real) com controle HTTP.",
    no_args_is_help=True,
)


def _rodando_no_windows() -> bool:
    return os.name == "nt"


@app.command("servir")
def servir(
    listen_host: Annotated[str, typer.Option("--listen-host")] = "127.0.0.1",
    listen_port: Annotated[int, typer.Option("--listen-port")] = 18290,
    peer_host: Annotated[str, typer.Option("--peer-host")] = "127.0.0.1",
    peer_port: Annotated[int, typer.Option("--peer-port")] = 18282,
    ctl_port: Annotated[int, typer.Option("--ctl-port")] = 18291,
    pidfile: Annotated[Path | None, typer.Option("--pidfile", help="Pidfile do relay")] = None,
) -> None:
    """Sobe o relay em primeiro plano ate SIGINT/SIGTERM."""
    if _rodando_no_windows():
        typer.echo(
            "relay erro=exige_wsl: rode 'relay servir' no WSL;"
            " no Windows o pidfile nao e visivel para wsl.exe",
            err=True,
        )
        raise typer.Exit(code=1)
    efetivo_pidfile = pidfile or ambiente.relay_pidfile_padrao()
    arquivos = ArquivosSistema()
    processos = ProcessosSistema()
    ativo = verificar_pidfile(efetivo_pidfile, arquivos=arquivos, processos=processos)
    if ativo is not None:
        typer.echo(f"relay ja ativo pid={ativo}", err=True)
        raise typer.Exit(code=1)
    try:
        tabela = carregar_tabela_chaves()
    except (OSError, ValueError) as exc:
        typer.echo(f"relay erro={exc}", err=True)
        raise typer.Exit(code=1) from None
    servidor = ServidorRelay(
        peer_host=peer_host,
        peer_port=peer_port,
        tabela=tabela,
        listen_host=listen_host,
        listen_port=listen_port,
        ctl_port=ctl_port,
    )
    pid = os.getpid()
    escrever_pidfile(efetivo_pidfile, pid, arquivos=arquivos)
    try:
        asyncio.run(servidor.servir())
    except KeyboardInterrupt:
        return
    except RuntimeError as exc:
        typer.echo(f"relay erro={exc}", err=True)
        raise typer.Exit(code=1) from None
    finally:
        remover_pidfile(efetivo_pidfile, pid, arquivos=arquivos)


@app.command("status")
def status(
    ctl_url: Annotated[
        str, typer.Option("--ctl-url", help="URL base do controle HTTP do relay")
    ] = "http://127.0.0.1:18291",
    pidfile: Annotated[Path | None, typer.Option("--pidfile", help="Pidfile do relay")] = None,
    json_saida: Annotated[bool, typer.Option("--json", help="Saida legivel por maquina")] = False,
) -> None:
    """Consulta GET /status do relay e o pidfile."""
    efetivo_pidfile = pidfile or ambiente.relay_pidfile_padrao()
    url = ctl_url if ctl_url.endswith("/status") else ctl_url.rstrip("/") + "/status"
    resposta = consultar_status_relay(url)
    ok = resposta is not None
    connection = resposta.get("connection") if resposta is not None else None
    pid = ControleRelaySistema(
        arquivos=ArquivosSistema(),
        processos=ProcessosSistema(),
        relogio=RelogioSistema(),
    ).consultar_pidfile(efetivo_pidfile)
    dados = {
        "ok": ok,
        "url": url,
        "connection": connection,
        "pidfile": pid.caminho,
        "presente": pid.presente,
        "pid": pid.pid,
        "vivo": pid.vivo,
    }
    if json_saida:
        typer.echo(json.dumps(dados, ensure_ascii=True, sort_keys=True))
    else:
        typer.echo(
            f"RELAY ok={ok} url={url} connection={connection}"
            f" pidfile={pid.caminho} presente={pid.presente} pid={pid.pid} vivo={pid.vivo}"
        )
    if not ok:
        raise typer.Exit(code=1)
