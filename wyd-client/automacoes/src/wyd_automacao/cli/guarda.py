"""Comando interno `guarda vigiar`: recupera a sessao se o processo pai morrer."""

from __future__ import annotations

from pathlib import Path
from typing import Annotated

import typer

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.adaptadores.captura import CapturaCliSistema
from wyd_automacao.adaptadores.config import ambiente
from wyd_automacao.adaptadores.processo import ProcessosSistema
from wyd_automacao.adaptadores.relogio import RelogioSistema
from wyd_automacao.aplicacao.guarda import ParametrosVigia, vigiar
from wyd_automacao.aplicacao.recuperacao_sessao import RecuperadorSessao

app = typer.Typer(
    name="guarda",
    help="Guarda de recuperacao da automacao (uso interno dos fluxos).",
    no_args_is_help=True,
)


@app.command("vigiar")
def comando_vigiar(
    pai: Annotated[int, typer.Option("--pai", min=1, help="PID do processo principal")],
    sessao: Annotated[str, typer.Option("--sessao", help="ID da sessao de captura")],
    capture_root: Annotated[
        Path | None, typer.Option("--capture-root", help="Raiz das sessoes de captura")
    ] = None,
    client_dir: Annotated[
        Path | None, typer.Option("--client-dir", help="Diretorio do cliente 7662")
    ] = None,
    bin_dir: Annotated[
        Path | None, typer.Option("--bin-dir", help="Diretorio do CLI/ECAP de captura")
    ] = None,
    parar: Annotated[
        Path | None, typer.Option("--parar", help="Arquivo cuja existencia pede parada limpa")
    ] = None,
    log_arquivo: Annotated[Path | None, typer.Option("--log", help="Log da guarda")] = None,
) -> None:
    """Vigia o processo pai e recupera a sessao se ele morrer sem parada limpa."""
    efetivo_capture = capture_root or ambiente.capture_root_padrao()
    efetivo_client = client_dir or ambiente.client_dir_padrao()
    efetivo_bin = bin_dir or ambiente.bin_dir_padrao()
    arquivos = ArquivosSistema()
    processos = ProcessosSistema()
    relogio = RelogioSistema()
    recuperador = RecuperadorSessao(
        arquivos=arquivos,
        processos=processos,
        relogio=relogio,
        captura=CapturaCliSistema(),
        originais_dir=ambiente.originais_root(),
    )
    vigiar(
        parametros=ParametrosVigia(
            pai=pai,
            session_id=sessao,
            capture_root=efetivo_capture,
            client_dir=efetivo_client,
            bin_dir=efetivo_bin,
            parar=parar,
            logs_dir=ambiente.logs_root(),
            incompletas_root=ambiente.sessoes_incompletas_root(efetivo_capture),
        ),
        arquivos=arquivos,
        processos=processos,
        relogio=relogio,
        recuperador=recuperador,
        log_arquivo=log_arquivo,
    )
