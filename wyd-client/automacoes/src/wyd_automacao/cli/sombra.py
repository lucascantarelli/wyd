"""Comando `sombra observar`: evidencia passiva durante um fluxo real."""

from __future__ import annotations

import json
import os
from datetime import datetime
from pathlib import Path
from typing import Annotated

import typer

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.adaptadores.config import ambiente
from wyd_automacao.adaptadores.relogio import RelogioSistema
from wyd_automacao.adaptadores.windows.janela import JanelaWindows
from wyd_automacao.adaptadores.windows.ocr_winrt import OcrWinRt
from wyd_automacao.adaptadores.windows.processo import ProcessosWindows
from wyd_automacao.adaptadores.windows.tela_mss import TelaMss
from wyd_automacao.aplicacao.sombra import executar_sombra

app = typer.Typer(
    name="sombra",
    help="Observador passivo: gera evidencia da tela/log sem agir no cliente.",
    no_args_is_help=True,
)


@app.command("observar")
def observar(
    client_dir: Annotated[
        Path | None, typer.Option("--client-dir", help="Diretorio do cliente 7662")
    ] = None,
    saida: Annotated[
        Path | None, typer.Option("--saida", help="Diretorio de evidencias da sombra")
    ] = None,
    parada: Annotated[
        Path | None,
        typer.Option("--parada", help="Arquivo cuja existencia encerra a observacao"),
    ] = None,
    intervalo_s: Annotated[float, typer.Option("--intervalo-s", min=0.1)] = 2.0,
    max_pngs: Annotated[int, typer.Option("--max-pngs", min=0)] = 60,
    timeout_s: Annotated[float | None, typer.Option("--timeout-s", min=0.1)] = None,
    json_saida: Annotated[bool, typer.Option("--json", help="Saida legivel por maquina")] = False,
) -> None:
    """Observa o cliente sem clicar nem digitar e grava eventos/PNGs."""
    if os.name != "nt":
        typer.echo("sombra observar exige Windows (adaptadores reais)", err=True)
        raise typer.Exit(code=1)
    relogio = RelogioSistema()
    carimbo = datetime.now().strftime("%Y%m%d-%H%M%S")
    destino = saida or (ambiente.evidencias_root() / f"sombra-{carimbo}")
    resultado = executar_sombra(
        processos=ProcessosWindows(),
        janela=JanelaWindows(),
        tela=TelaMss(),
        ocr=OcrWinRt(),
        arquivos=ArquivosSistema(),
        relogio=relogio,
        client_dir=client_dir or ambiente.client_dir_padrao(),
        saida_dir=destino,
        arquivo_parada=parada,
        intervalo_s=intervalo_s,
        max_pngs=max_pngs,
        timeout_s=timeout_s,
    )
    if json_saida:
        typer.echo(json.dumps(resultado.resumo, ensure_ascii=True, sort_keys=True))
    else:
        typer.echo(
            f"SOMBRA ok={resultado.ok} eventos={resultado.eventos}"
            f" pngs={resultado.pngs} saida={resultado.saida}"
        )
    if not resultado.ok:
        raise typer.Exit(code=1)
