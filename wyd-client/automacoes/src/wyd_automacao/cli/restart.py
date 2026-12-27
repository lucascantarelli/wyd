"""Comando `restart validar`: fluxo real de Restart/last_city."""

from __future__ import annotations

import json
import os
import re
from contextlib import suppress
from datetime import datetime
from pathlib import Path
from typing import Annotated

import typer

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.adaptadores.captura import CapturaCliSistema
from wyd_automacao.adaptadores.config import ambiente
from wyd_automacao.adaptadores.config.credenciais import CredenciaisAmbienteSistema
from wyd_automacao.adaptadores.controle_relay_fluxo import ControleRelayHttp
from wyd_automacao.adaptadores.guarda import GuardaSistema
from wyd_automacao.adaptadores.log_servidor import LogServidorSistema
from wyd_automacao.adaptadores.rede import RedeSistema
from wyd_automacao.adaptadores.relogio import RelogioSistema
from wyd_automacao.adaptadores.windows.entrada import EntradaWindows
from wyd_automacao.adaptadores.windows.janela import JanelaWindows
from wyd_automacao.adaptadores.windows.ocr_winrt import OcrWinRt
from wyd_automacao.adaptadores.windows.processo import ProcessosWindows
from wyd_automacao.adaptadores.windows.tela_mss import TelaMss
from wyd_automacao.aplicacao.fluxo_restart import (
    POSICAO_SALVA_NOATUM,
    DependenciasRestart,
    executar_fluxo_restart,
)
from wyd_automacao.cli.execucao import adquirir_trava_execucao

app = typer.Typer(
    name="restart",
    help="Validacao real de Restart/last_city pelo relay dev-only.",
    no_args_is_help=True,
)


def _stamp(relogio: RelogioSistema) -> str:
    agora = relogio.agora_utc()
    instante = datetime.fromisoformat(agora.replace("Z", "+00:00"))
    return instante.strftime("%Y%m%d-%H%M%S")


def _fora_do_repositorio(caminho: Path, nome: str) -> None:
    texto = str(caminho)
    if re.search(r"(?i)repositorios[\\/]wyd", texto) or re.match(r"(?i)^\\\\wsl", texto):
        typer.echo(f"{nome} nao pode ficar no repositorio; use um diretorio fora de wyd", err=True)
        raise typer.Exit(code=1)


@app.command("validar")
def validar(
    client_dir_a: Annotated[
        Path, typer.Option("--client-dir-a", help="Diretorio do cliente A")
    ] = Path("D:/wyd-client/client"),
    capture_root: Annotated[
        Path | None, typer.Option("--capture-root", help="Raiz das sessoes de captura")
    ] = None,
    peer_relay: Annotated[
        str, typer.Option("--peer-relay", help="Peer do relay dev-only (host:porta)")
    ] = "127.0.0.1:18290",
    peer_real: Annotated[
        str, typer.Option("--peer-real", help="Canal real (host:porta)")
    ] = "127.0.0.1:18282",
    ctl_url: Annotated[
        str, typer.Option("--ctl-url", help="Controle HTTP do relay")
    ] = "http://127.0.0.1:18291",
    health_url: Annotated[
        str, typer.Option("--health-url", help="Health do canal real")
    ] = "http://127.0.0.1:17102/ready",
    log_servidor: Annotated[
        str, typer.Option("--log-servidor", help="Log do canal real")
    ] = "/tmp/wyd-server-2.log",  # noqa: S108 - contrato legado
    log_relay: Annotated[
        str, typer.Option("--log-relay", help="Log do relay dev-only")
    ] = "/tmp/relay-restart.log",  # noqa: S108 - contrato legado
    session_id_base: Annotated[
        str, typer.Option("--session-id-base", help="Prefixo do ID das sessoes")
    ] = "",
    scenario: Annotated[str, typer.Option("--scenario", help="Cenario da ficha")] = "F-cena",
    operador: Annotated[str, typer.Option("--operador", help="Operador na ficha")] = (
        "Automacao Dev"
    ),
    evidencias_dir: Annotated[
        Path | None, typer.Option("--evidencias-dir", help="Diretorio de evidencias")
    ] = None,
    env_file: Annotated[
        Path | None, typer.Option("--env-file", help="Arquivo .env alternativo")
    ] = None,
    last_city_esperada: Annotated[
        int, typer.Option("--last-city-esperada", help="Cidade de nascimento esperada no retorno")
    ] = 0,
    spawn_x: Annotated[
        int, typer.Option("--spawn-x", help="Spawn esperado da cidade de nascimento")
    ] = 2096,
    spawn_y: Annotated[
        int, typer.Option("--spawn-y", help="Spawn esperado da cidade de nascimento")
    ] = 2096,
    posicao_salva_x: Annotated[
        int,
        typer.Option("--posicao-salva-x", help="X da posicao salva esperada em Noatum"),
    ] = POSICAO_SALVA_NOATUM[0],
    posicao_salva_y: Annotated[
        int,
        typer.Option("--posicao-salva-y", help="Y da posicao salva esperada em Noatum"),
    ] = POSICAO_SALVA_NOATUM[1],
    noatum_x_min: Annotated[int, typer.Option("--noatum-x-min")] = 1036,
    noatum_x_max: Annotated[int, typer.Option("--noatum-x-max")] = 1072,
    noatum_y_min: Annotated[int, typer.Option("--noatum-y-min")] = 1700,
    noatum_y_max: Annotated[int, typer.Option("--noatum-y-max")] = 1760,
    sem_salvar_evidencias: Annotated[
        bool, typer.Option("--sem-salvar-evidencias", help="Nao salva PNGs de evidencia")
    ] = False,
    json_saida: Annotated[bool, typer.Option("--json", help="Saida legivel por maquina")] = False,
) -> None:
    """Executa o fluxo real de Restart/last_city no Windows."""
    if os.name != "nt":
        typer.echo("restart validar exige Windows (adaptadores reais)", err=True)
        raise typer.Exit(code=1)
    if not re.fullmatch(r"[A-Za-z0-9._-]+", scenario):
        raise typer.BadParameter("scenario invalido")
    if session_id_base and not re.fullmatch(r"[A-Za-z0-9._-]+", session_id_base):
        raise typer.BadParameter("session-id-base invalido")
    relogio = RelogioSistema()
    carimbo = _stamp(relogio)
    efetivo_capture = capture_root or ambiente.capture_root_padrao()
    efetivo_ev = evidencias_dir or (ambiente.evidencias_root() / f"restart-last-city-{carimbo}")
    _fora_do_repositorio(efetivo_ev, "evidencias")
    _fora_do_repositorio(efetivo_capture, "capturas")
    base = session_id_base or f"restart-auto-{carimbo}"
    arquivos = ArquivosSistema()
    deps = DependenciasRestart(
        client_dir_a=client_dir_a,
        capture_root=efetivo_capture,
        bin_dir=ambiente.bin_dir_padrao(),
        logs_dir=ambiente.logs_root(),
        originais_dir=ambiente.originais_root(),
        evidencias_dir=efetivo_ev,
        session_id_base=base,
        scenario=scenario,
        operador=operador,
        peer_relay=peer_relay,
        peer_real=peer_real,
        ctl_url=ctl_url,
        health_url=health_url,
        log_canal=log_servidor,
        log_relay=log_relay,
        last_city_esperada=last_city_esperada,
        spawn_x=spawn_x,
        spawn_y=spawn_y,
        posicao_salva_x=posicao_salva_x,
        posicao_salva_y=posicao_salva_y,
        noatum_x_min=noatum_x_min,
        noatum_x_max=noatum_x_max,
        noatum_y_min=noatum_y_min,
        noatum_y_max=noatum_y_max,
        salvar_evidencias=not sem_salvar_evidencias,
    )
    trava = adquirir_trava_execucao(json_saida=json_saida)
    guarda = GuardaSistema()
    try:
        guarda.iniciar(
            session_id=deps.id_sessao_a(),
            capture_root=deps.capture_root,
            client_dir=deps.client_dir_a,
            bin_dir=deps.bin_dir,
        )
        resultado = executar_fluxo_restart(
            deps=deps,
            captura=CapturaCliSistema(health_url=health_url),
            credenciais=CredenciaisAmbienteSistema(env_file=env_file),
            log_canal=LogServidorSistema(caminho=log_servidor),
            log_relay=LogServidorSistema(caminho=log_relay),
            processos=ProcessosWindows(),
            janela=JanelaWindows(),
            entrada=EntradaWindows(relogio=relogio),
            tela=TelaMss(),
            ocr=OcrWinRt(),
            arquivos=arquivos,
            relogio=relogio,
            rede=RedeSistema(),
            controle_relay=ControleRelayHttp(ctl_url),
        )
    finally:
        with suppress(Exception):
            guarda.parar(deps.id_sessao_a())
        trava.liberar()
    if json_saida:
        typer.echo(
            json.dumps(
                {
                    "ok": resultado.ok,
                    "codigo_saida": resultado.codigo_saida,
                    "evidencias": str(resultado.evidencias),
                    "relatorio": str(resultado.relatorio),
                    "resumo": str(resultado.resumo_json),
                    "total": resultado.coletor.total,
                    "passou": resultado.coletor.passou,
                    "falhou": resultado.coletor.falhou,
                    "resultados": [
                        {
                            "id": item.id,
                            "status": item.status,
                            "nome": item.nome,
                            "observado": item.observado,
                        }
                        for item in resultado.coletor.resultados
                    ],
                },
                ensure_ascii=True,
                sort_keys=True,
            )
        )
    else:
        for linha in resultado.linhas:
            typer.echo(linha)
    if resultado.codigo_saida != 0:
        raise typer.Exit(code=resultado.codigo_saida)
