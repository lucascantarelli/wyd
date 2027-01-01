"""Comando `gm dois-clientes`: notice e goto reais entre dois clientes."""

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
from wyd_automacao.adaptadores.config.credenciais import CredenciaisAdminSistema
from wyd_automacao.adaptadores.guarda import GuardaSistema
from wyd_automacao.adaptadores.log_servidor import LogServidorSistema
from wyd_automacao.adaptadores.relogio import RelogioSistema
from wyd_automacao.adaptadores.windows.entrada import EntradaWindows
from wyd_automacao.adaptadores.windows.janela import JanelaWindows
from wyd_automacao.adaptadores.windows.processo import ProcessosWindows
from wyd_automacao.adaptadores.windows.tela_mss import TelaMss
from wyd_automacao.aplicacao.fluxo_gm_dois_clientes import executar_fluxo_gm_dois_clientes
from wyd_automacao.aplicacao.gm_dois_clientes_apoio import DependenciasGmDoisClientes
from wyd_automacao.cli.execucao import adquirir_trava_execucao

app = typer.Typer(
    name="gm",
    help="Capturas reais de GM com dois clientes (notice/goto).",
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


@app.command("dois-clientes")
def dois_clientes(
    sessao: Annotated[str, typer.Option("--sessao", help="Prefixo do ID das sessoes (a/b)")] = "",
    alvo_b: Annotated[
        str, typer.Option("--alvo-b", help="Nome do personagem do segundo cliente")
    ] = "",
    client_dir_a: Annotated[
        Path, typer.Option("--client-dir-a", help="Diretorio do cliente A")
    ] = Path("D:/wyd-client/client"),
    client_dir_b: Annotated[
        Path, typer.Option("--client-dir-b", help="Diretorio do cliente B")
    ] = Path("D:/wyd-client/client-b"),
    capture_root: Annotated[
        Path | None, typer.Option("--capture-root", help="Raiz das sessoes de captura")
    ] = None,
    evidencias_dir: Annotated[
        Path | None, typer.Option("--evidencias-dir", help="Diretorio de evidencias")
    ] = None,
    peer: Annotated[str, typer.Option("--peer", help="Canal real (host:porta)")] = (
        "127.0.0.1:8281"
    ),
    health_url: Annotated[
        str, typer.Option("--health-url", help="Health do canal real")
    ] = "http://127.0.0.1:7101/health",
    log_servidor: Annotated[
        str, typer.Option("--log-servidor", help="Log do canal real")
    ] = "/tmp/wyd-server-1.log",  # noqa: S108 - contrato legado
    operador: Annotated[str, typer.Option("--operador", help="Operador na ficha")] = (
        "Automacao Dev"
    ),
    env_file: Annotated[
        Path | None, typer.Option("--env-file", help="Arquivo .env alternativo")
    ] = None,
    sem_salvar_evidencias: Annotated[
        bool, typer.Option("--sem-salvar-evidencias", help="Nao salva PNGs de evidencia")
    ] = False,
    json_saida: Annotated[bool, typer.Option("--json", help="Saida legivel por maquina")] = False,
) -> None:
    """Executa notice e goto de A para B com dois clientes reais no Windows."""
    if os.name != "nt":
        typer.echo("gm dois-clientes exige Windows (adaptadores reais)", err=True)
        raise typer.Exit(code=1)
    alvo = alvo_b.strip()
    if not alvo or not re.fullmatch(r"[A-Za-z0-9 ._-]{1,40}", alvo):
        raise typer.BadParameter("--alvo-b obrigatorio (nome ASCII do personagem B)")
    relogio = RelogioSistema()
    carimbo = _stamp(relogio)
    id_base = sessao or f"gm-dois-clientes-{carimbo}"
    if not re.fullmatch(r"[A-Za-z0-9._-]+", id_base):
        raise typer.BadParameter("sessao invalida")
    if client_dir_a.resolve() == client_dir_b.resolve():
        typer.echo("client-dir-a e client-dir-b precisam ser diretorios distintos", err=True)
        raise typer.Exit(code=1)
    efetivo_capture = capture_root or ambiente.capture_root_padrao()
    efetivo_ev = evidencias_dir or (ambiente.evidencias_root() / id_base)
    _fora_do_repositorio(efetivo_ev, "evidencias")
    _fora_do_repositorio(efetivo_capture, "capturas")
    try:
        admin = CredenciaisAdminSistema(env_file=env_file)
        credenciais_a = admin.obter_indice(0)
        credenciais_b = admin.obter_indice(1)
    except (OSError, RuntimeError, ValueError) as exc:
        typer.echo(f"credenciais admin indisponiveis: {exc}", err=True)
        raise typer.Exit(code=1) from None
    arquivos = ArquivosSistema()
    deps = DependenciasGmDoisClientes(
        client_dir_a=client_dir_a,
        client_dir_b=client_dir_b,
        capture_root=efetivo_capture,
        bin_dir=ambiente.bin_dir_padrao(),
        logs_dir=ambiente.logs_root(),
        originais_dir=ambiente.originais_root(),
        evidencias_dir=efetivo_ev,
        session_id_base=id_base,
        alvo_b=alvo,
        operador=operador,
        peer=peer,
        salvar_evidencias=not sem_salvar_evidencias,
    )
    clientes = (
        (deps.id_sessao_a(), deps.client_dir_a),
        (deps.id_sessao_b(), deps.client_dir_b),
    )
    trava = adquirir_trava_execucao(json_saida=json_saida)
    guarda = GuardaSistema()
    try:
        for sessao_id, client_dir in clientes:
            guarda.iniciar(
                session_id=sessao_id,
                capture_root=deps.capture_root,
                client_dir=client_dir,
                bin_dir=deps.bin_dir,
            )
        resultado = executar_fluxo_gm_dois_clientes(
            deps=deps,
            captura=CapturaCliSistema(health_url=health_url),
            credenciais_a=credenciais_a,
            credenciais_b=credenciais_b,
            log_canal=LogServidorSistema(caminho=log_servidor),
            processos=ProcessosWindows(),
            janela=JanelaWindows(),
            entrada=EntradaWindows(relogio=relogio),
            tela=TelaMss(),
            arquivos=arquivos,
            relogio=relogio,
        )
    finally:
        for sessao_id, _ in clientes:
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
                    "resumo": str(resultado.resumo_json),
                    "linhas": list(resultado.linhas),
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
