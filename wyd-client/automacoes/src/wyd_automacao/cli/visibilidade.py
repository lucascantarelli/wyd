"""Comando `visibilidade validar`: fluxo real com dois clientes e rota fixa."""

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
from wyd_automacao.adaptadores.config.credenciais import (
    CredenciaisAdminSistema,
    CredenciaisAmbienteSistema,
)
from wyd_automacao.adaptadores.guarda import GuardaSistema
from wyd_automacao.adaptadores.log_servidor import LogServidorSistema
from wyd_automacao.adaptadores.rede import RedeSistema
from wyd_automacao.adaptadores.relogio import RelogioSistema
from wyd_automacao.adaptadores.windows.entrada import EntradaWindows
from wyd_automacao.adaptadores.windows.janela import JanelaWindows
from wyd_automacao.adaptadores.windows.processo import ProcessosWindows
from wyd_automacao.adaptadores.windows.tela_mss import TelaMss
from wyd_automacao.aplicacao.fluxo_visibilidade import (
    DependenciasVisibilidade,
    executar_fluxo_visibilidade,
)
from wyd_automacao.cli.execucao import adquirir_trava_execucao

app = typer.Typer(
    name="visibilidade",
    help="Validacao real de visibilidade com dois clientes e rota fixa Armia/Noatum.",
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
    client_dir_b: Annotated[
        Path, typer.Option("--client-dir-b", help="Diretorio do cliente B")
    ] = Path("C:/WYD/cliente-b"),
    capture_root: Annotated[
        Path | None, typer.Option("--capture-root", help="Raiz das sessoes de captura")
    ] = None,
    peer: Annotated[
        str, typer.Option("--peer", help="Canal real (host:porta)")
    ] = "127.0.0.1:18282",
    health_url: Annotated[
        str, typer.Option("--health-url", help="Health do canal real")
    ] = "http://127.0.0.1:17102/ready",
    log_servidor: Annotated[
        str, typer.Option("--log-servidor", help="Log do canal real")
    ] = "/tmp/wyd-server-2.log",  # noqa: S108 - contrato legado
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
    sem_salvar_evidencias: Annotated[
        bool, typer.Option("--sem-salvar-evidencias", help="Nao salva PNGs de evidencia")
    ] = False,
    json_saida: Annotated[bool, typer.Option("--json", help="Saida legivel por maquina")] = False,
) -> None:
    """Executa o fluxo real de visibilidade com dois clientes no Windows."""
    if os.name != "nt":
        typer.echo("visibilidade validar exige Windows (adaptadores reais)", err=True)
        raise typer.Exit(code=1)
    if not re.fullmatch(r"[A-Za-z0-9._-]+", scenario):
        raise typer.BadParameter("scenario invalido")
    if session_id_base and not re.fullmatch(r"[A-Za-z0-9._-]+", session_id_base):
        raise typer.BadParameter("session-id-base invalido")
    if client_dir_a.resolve() == client_dir_b.resolve():
        typer.echo("ClientDirA e ClientDirB precisam ser diretorios distintos", err=True)
        raise typer.Exit(code=1)
    relogio = RelogioSistema()
    carimbo = _stamp(relogio)
    efetivo_capture = capture_root or ambiente.capture_root_padrao()
    efetivo_ev = evidencias_dir or (
        ambiente.evidencias_root() / f"visibilidade-dois-clientes-{carimbo}"
    )
    _fora_do_repositorio(efetivo_ev, "evidencias")
    _fora_do_repositorio(efetivo_capture, "capturas")
    base = session_id_base or f"visib-auto-{carimbo}"
    try:
        credenciais_b = CredenciaisAdminSistema(env_file=env_file).obter_b()
    except (OSError, RuntimeError, ValueError) as exc:
        typer.echo(f"credenciais do cliente B indisponiveis: {exc}", err=True)
        raise typer.Exit(code=1) from None
    arquivos = ArquivosSistema()
    deps = DependenciasVisibilidade(
        client_dir_a=client_dir_a,
        client_dir_b=client_dir_b,
        capture_root=efetivo_capture,
        bin_dir=ambiente.bin_dir_padrao(),
        logs_dir=ambiente.logs_root(),
        originais_dir=ambiente.originais_root(),
        evidencias_dir=efetivo_ev,
        session_id_base=base,
        scenario=scenario,
        operador=operador,
        peer=peer,
        health_url=health_url,
        log_canal=log_servidor,
        salvar_evidencias=not sem_salvar_evidencias,
    )
    trava = adquirir_trava_execucao(json_saida=json_saida)
    guarda = GuardaSistema()
    try:
        for sessao_id, client_dir in (
            (deps.id_sessao_a(), deps.client_dir_a),
            (deps.id_sessao_b(), deps.client_dir_b),
        ):
            guarda.iniciar(
                session_id=sessao_id,
                capture_root=deps.capture_root,
                client_dir=client_dir,
                bin_dir=deps.bin_dir,
            )
        resultado = executar_fluxo_visibilidade(
            deps=deps,
            captura=CapturaCliSistema(health_url=health_url),
            credenciais=CredenciaisAmbienteSistema(env_file=env_file),
            credenciais_b=credenciais_b,
            log_canal=LogServidorSistema(caminho=log_servidor),
            processos=ProcessosWindows(),
            janela=JanelaWindows(),
            entrada=EntradaWindows(relogio=relogio),
            tela=TelaMss(),
            arquivos=arquivos,
            relogio=relogio,
            rede=RedeSistema(),
        )
    finally:
        for sessao_id in (deps.id_sessao_a(), deps.id_sessao_b()):
            with suppress(Exception):
                guarda.parar(sessao_id)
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
