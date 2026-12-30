"""Comando `launcher validar`: fluxo real do launcher e sync de canais."""

from __future__ import annotations

import json
import os
from datetime import datetime
from pathlib import Path
from typing import Annotated

import typer

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.adaptadores.config import ambiente
from wyd_automacao.adaptadores.rede import RedeSistema
from wyd_automacao.adaptadores.relogio import RelogioSistema
from wyd_automacao.adaptadores.windows.janela import JanelaWindows
from wyd_automacao.adaptadores.windows.processo import ProcessosWindows
from wyd_automacao.aplicacao.validacao_launcher import validar_launcher
from wyd_automacao.cli.execucao import adquirir_trava_execucao

app = typer.Typer(
    name="launcher",
    help="Validacao real do launcher e dos arquivos de canais.",
    no_args_is_help=True,
)


def _stamp(relogio: RelogioSistema) -> str:
    agora = relogio.agora_utc()
    instante = datetime.fromisoformat(agora.replace("Z", "+00:00"))
    return instante.strftime("%Y%m%d-%H%M%S")


@app.command("validar")
def validar(
    client_dir: Annotated[
        Path | None, typer.Option("--client-dir", help="Diretorio do cliente 7662")
    ] = None,
    canais_url: Annotated[
        str | None,
        typer.Option("--canais-url", help="URL de /api/canais usada pelo launcher"),
    ] = None,
    evidencias_dir: Annotated[
        Path | None, typer.Option("--evidencias-dir", help="Diretorio de evidencias")
    ] = None,
    json_saida: Annotated[bool, typer.Option("--json", help="Saida legivel por maquina")] = False,
) -> None:
    """Abre o launcher real no Windows e confere `serverlist.bin`/`sn.bin` e `Config.bin`."""
    if os.name != "nt":
        typer.echo("launcher validar exige Windows (adaptadores reais)", err=True)
        raise typer.Exit(code=1)
    relogio = RelogioSistema()
    arquivos = ArquivosSistema()
    efetivo_client = client_dir or ambiente.client_dir_padrao()
    efetivo_url = canais_url or ambiente.launcher_canais_url_padrao()
    carimbo = _stamp(relogio)
    efetivo_ev = evidencias_dir or (ambiente.evidencias_root() / f"launcher-canais-{carimbo}")
    trava = adquirir_trava_execucao(json_saida=json_saida)
    try:
        try:
            resultado = validar_launcher(
                client_dir=efetivo_client,
                canais_url=efetivo_url,
                processos=ProcessosWindows(),
                janela=JanelaWindows(),
                arquivos=arquivos,
                relogio=relogio,
                portal=RedeSistema(),
            )
        except (RuntimeError, ValueError, OSError) as exc:
            if json_saida:
                typer.echo(
                    json.dumps({"ok": False, "erro": str(exc)}, ensure_ascii=True, sort_keys=True)
                )
            else:
                typer.echo(f"LAUNCHER erro: {exc}", err=True)
            raise typer.Exit(code=1) from None
        arquivos.garantir_diretorio(efetivo_ev)
        resumo = efetivo_ev / "resumo.json"
        dados = resultado.para_dict(evidencias=str(efetivo_ev))
        arquivos.escrever_atomico(
            resumo,
            json.dumps(dados, ensure_ascii=True, indent=2, sort_keys=True) + "\n",
        )
    finally:
        trava.liberar()
    if json_saida:
        saida = dict(dados)
        saida["resumo"] = str(resumo)
        typer.echo(json.dumps(saida, ensure_ascii=True, sort_keys=True))
    else:
        for linha in resultado.linhas():
            typer.echo(linha)
        typer.echo(f"EVIDENCIAS {efetivo_ev}")
    if not resultado.ok:
        raise typer.Exit(code=1)
