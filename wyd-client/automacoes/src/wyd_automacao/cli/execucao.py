"""Trava de execucao compartilhada pelos comandos reais da CLI."""

from __future__ import annotations

import json
import os

import typer

from wyd_automacao.adaptadores.config import ambiente
from wyd_automacao.adaptadores.relogio import RelogioSistema
from wyd_automacao.adaptadores.trava import TravaArquivo, TravaOcupadaError


def adquirir_trava_execucao(*, json_saida: bool) -> TravaArquivo:
    """Adquire `execucao.lock` ou sai com codigo 3 se outra automacao estiver ativa."""
    conteudo = json.dumps(
        {"pid": os.getpid(), "inicio_utc": RelogioSistema().agora_utc()}, sort_keys=True
    )
    trava = TravaArquivo(ambiente.logs_root() / "execucao.lock", conteudo=conteudo + "\n")
    try:
        trava.adquirir()
    except TravaOcupadaError:
        if json_saida:
            typer.echo(
                json.dumps(
                    {"ok": False, "bloqueado": "execucao_em_andamento"},
                    ensure_ascii=True,
                    sort_keys=True,
                )
            )
        else:
            typer.echo("EXECUCAO bloqueado=execucao_em_andamento", err=True)
        raise typer.Exit(code=3) from None
    return trava
