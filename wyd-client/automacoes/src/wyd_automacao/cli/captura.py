"""Comandos `captura status` e `captura recuperar`."""

from __future__ import annotations

import json
import os
from pathlib import Path
from typing import Annotated

import typer

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.adaptadores.captura import CapturaCliSistema
from wyd_automacao.adaptadores.config import ambiente
from wyd_automacao.adaptadores.processo import ProcessosSistema
from wyd_automacao.adaptadores.relay_sistema import ControleRelaySistema
from wyd_automacao.adaptadores.relogio import RelogioSistema
from wyd_automacao.adaptadores.trava import TravaArquivo, TravaOcupadaError
from wyd_automacao.aplicacao.recuperacao import Recuperador
from wyd_automacao.aplicacao.recuperacao_sessao import RecuperadorSessao
from wyd_automacao.aplicacao.status import ARQUIVOS_DE_ESTADO, consultar_status_captura
from wyd_automacao.dominio.estado import interpretar_estado_execucao

app = typer.Typer(
    name="captura",
    help="Consulta e recuperacao do estado ativo das capturas.",
    no_args_is_help=True,
)

_ARQUIVOS_POR_FLUXO = dict(ARQUIVOS_DE_ESTADO)
_ROTULOS = {
    "restart": "RECUPERACAO_RESTART",
    "visibilidade": "RECUPERACAO_VISIBILIDADE",
}


@app.command("status")
def status(
    logs_dir: Annotated[
        Path | None, typer.Option("--logs-dir", help="Diretorio dos estados ativos")
    ] = None,
    pidfile: Annotated[
        Path | None, typer.Option("--pidfile", help="Pidfile do relay de Restart")
    ] = None,
    json_saida: Annotated[bool, typer.Option("--json", help="Saida legivel por maquina")] = False,
) -> None:
    """Mostra os estados ativos e o pidfile do relay sem alterar nada."""
    efetivo_logs = logs_dir or ambiente.logs_root()
    efetivo_pidfile = pidfile or ambiente.relay_pidfile_padrao()
    arquivos = ArquivosSistema()
    processos = ProcessosSistema()
    relogio = RelogioSistema()
    resultado = consultar_status_captura(
        arquivos=arquivos,
        relay=ControleRelaySistema(arquivos=arquivos, processos=processos, relogio=relogio),
        logs_dir=efetivo_logs,
        pidfile=efetivo_pidfile,
    )
    if json_saida:
        typer.echo(json.dumps(resultado.para_dict(), ensure_ascii=True, sort_keys=True))
        return
    for fluxo in resultado.fluxos:
        if not fluxo.presente:
            typer.echo(f"CAPTURA fluxo={fluxo.fluxo} estado=ausente arquivo={fluxo.arquivo}")
        elif not fluxo.valido:
            typer.echo(
                f"CAPTURA fluxo={fluxo.fluxo} estado=ilegivel arquivo={fluxo.arquivo}"
                f" erro={fluxo.erro}"
            )
        else:
            sessoes = ",".join(f"{item.nome}:{item.sessao}" for item in fluxo.sessoes)
            typer.echo(
                f"CAPTURA fluxo={fluxo.fluxo} estado=ativa arquivo={fluxo.arquivo}"
                f" inicio_utc={fluxo.inicio_utc} sessoes={sessoes or '(nenhuma)'}"
            )
    relay = resultado.relay
    typer.echo(
        f"CAPTURA relay pidfile={relay.caminho} presente={relay.presente}"
        f" pid={relay.pid} vivo={relay.vivo}"
    )


@app.command("recuperar")
def recuperar(
    fluxo: Annotated[
        str,
        typer.Option("--fluxo", help="restart, visibilidade ou todos"),
    ] = "todos",
    estado_arquivo: Annotated[
        Path | None,
        typer.Option("--estado-arquivo", help="Estado alternativo (exige fluxo unico)"),
    ] = None,
    logs_dir: Annotated[
        Path | None, typer.Option("--logs-dir", help="Diretorio dos estados ativos")
    ] = None,
    pidfile: Annotated[
        Path | None, typer.Option("--pidfile", help="Pidfile do relay de Restart")
    ] = None,
    sessoes_pendentes: Annotated[
        bool,
        typer.Option(
            "--sessoes-pendentes",
            help="Recupera sessoes sem ficha em sessoes-incompletas (sem *-ativa.json)",
        ),
    ] = False,
    capture_root: Annotated[
        Path | None,
        typer.Option("--capture-root", help="Raiz das sessoes (com --sessoes-pendentes)"),
    ] = None,
    client_dir: Annotated[
        Path | None,
        typer.Option("--client-dir", help="Diretorio do cliente (com --sessoes-pendentes)"),
    ] = None,
    json_saida: Annotated[bool, typer.Option("--json", help="Saida legivel por maquina")] = False,
) -> None:
    """Recupera `*-ativa.json`, restaura originais e para o relay do Restart."""
    fluxo_normalizado = fluxo.strip().lower()
    if fluxo_normalizado not in ("restart", "visibilidade", "todos"):
        raise typer.BadParameter("fluxo deve ser restart, visibilidade ou todos")
    if estado_arquivo is not None and fluxo_normalizado == "todos":
        raise typer.BadParameter("--estado-arquivo exige --fluxo restart ou visibilidade")
    if sessoes_pendentes and (fluxo_normalizado != "todos" or estado_arquivo is not None):
        raise typer.BadParameter("--sessoes-pendentes nao combina com --fluxo ou --estado-arquivo")
    fluxos = ("restart", "visibilidade") if fluxo_normalizado == "todos" else (fluxo_normalizado,)
    efetivo_logs = logs_dir or ambiente.logs_root()
    efetivo_pidfile = pidfile or ambiente.relay_pidfile_padrao()
    arquivos = ArquivosSistema()
    processos = ProcessosSistema()
    relogio = RelogioSistema()
    trava = TravaArquivo(
        efetivo_logs / "execucao.lock",
        conteudo=json.dumps({"pid": os.getpid(), "inicio_utc": relogio.agora_utc()}, sort_keys=True)
        + "\n",
    )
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
            typer.echo("RECUPERACAO bloqueado=execucao_em_andamento")
        raise typer.Exit(code=3) from None

    saida: list[dict[str, object]] = []
    falhou = False
    try:
        recuperador = Recuperador(
            arquivos=arquivos,
            processos=processos,
            relogio=relogio,
            captura=CapturaCliSistema(),
            originais_dir=ambiente.originais_root(),
            relay=ControleRelaySistema(arquivos=arquivos, processos=processos, relogio=relogio),
        )
        bin_dir_padrao = ambiente.bin_dir_padrao()
        if sessoes_pendentes:
            efetivo_capture = capture_root or ambiente.capture_root_padrao()
            efetivo_client = client_dir or ambiente.client_dir_padrao()
            pendente = RecuperadorSessao(
                arquivos=arquivos,
                processos=processos,
                relogio=relogio,
                captura=CapturaCliSistema(),
                originais_dir=ambiente.originais_root(),
            ).recuperar_pendentes(
                capture_root=efetivo_capture,
                client_dir=efetivo_client,
                bin_dir=bin_dir_padrao,
                logs_dir=efetivo_logs,
                incompletas_root=ambiente.sessoes_incompletas_root(efetivo_capture),
            )
            dados_pendentes = {
                "ok": pendente.ok,
                "recuperadas": [
                    {
                        "sessao": item.session_id,
                        "motivo": item.motivo,
                        "ok": item.ok,
                        "wyd_original": item.wyd_original,
                        "serverlist_original": item.serverlist_original,
                        "sn_original": item.sn_original,
                        "processos_limpos": item.processos_limpos,
                        "sessao_final": item.sessao_final,
                    }
                    for item in pendente.recuperadas
                ],
                "estado": {
                    "ok": pendente.estado.ok,
                    "wyd_original": pendente.estado.wyd_original,
                    "serverlist_original": pendente.estado.serverlist_original,
                    "sn_original": pendente.estado.sn_original,
                },
            }
            if json_saida:
                typer.echo(json.dumps(dados_pendentes, ensure_ascii=True, sort_keys=True))
            else:
                for item in pendente.recuperadas:
                    typer.echo(
                        f"RECUPERACAO_PENDENTE sessao={item.session_id} ok={item.ok}"
                        f" processos_limpos={item.processos_limpos}"
                        f" sessao_final={item.sessao_final}"
                    )
                typer.echo(
                    f"RECUPERACAO_PENDENTE sessoes={len(pendente.recuperadas)}"
                    f" ok={pendente.ok} wyd={pendente.estado.wyd_original}"
                    f" serverlist={pendente.estado.serverlist_original}"
                    f" sn={pendente.estado.sn_original}"
                )
            if not pendente.ok:
                raise typer.Exit(code=1)
            return
        for nome_fluxo in fluxos:
            rotulo = _ROTULOS[nome_fluxo]
            arquivo_estado = (
                estado_arquivo
                if estado_arquivo is not None
                else efetivo_logs / _ARQUIVOS_POR_FLUXO[nome_fluxo]
            )
            if not arquivos.eh_arquivo(arquivo_estado):
                saida.append(
                    {
                        "fluxo": nome_fluxo,
                        "estado": "ausente",
                        "arquivo": str(arquivo_estado),
                    }
                )
                if not json_saida:
                    typer.echo(f"{rotulo} estado=ausente")
                continue
            try:
                estado = interpretar_estado_execucao(arquivos.ler_texto(arquivo_estado))
            except (OSError, ValueError) as exc:
                falhou = True
                saida.append(
                    {
                        "fluxo": nome_fluxo,
                        "estado": "ilegivel",
                        "arquivo": str(arquivo_estado),
                        "erro": str(exc),
                    }
                )
                if not json_saida:
                    typer.echo(f"{rotulo} estado=ilegivel erro={exc}")
                continue
            resultado = recuperador.executar(
                estado,
                bin_dir_padrao=bin_dir_padrao,
                relay_pidfile=efetivo_pidfile,
                parar_relay_em=(nome_fluxo == "restart"),
            )
            if resultado.ok:
                arquivos.remover(arquivo_estado)
            else:
                falhou = True
            saida.append(
                {
                    "fluxo": nome_fluxo,
                    "estado": "recuperado" if resultado.ok else "preservado",
                    "arquivo": str(arquivo_estado),
                    "ok": resultado.ok,
                    "processos_restantes": resultado.processos_restantes,
                    "relay_parado": resultado.relay_parado,
                    "resultados": [
                        {
                            "cliente": item.nome,
                            "sessao": item.sessao,
                            "ok": item.ok,
                            "arquivos_originais": item.arquivos_originais,
                        }
                        for item in resultado.resultados
                    ],
                }
            )
            if json_saida:
                continue
            for sessao_fluxo in resultado.resultados:
                typer.echo(
                    f"{rotulo} cliente={sessao_fluxo.nome} sessao={sessao_fluxo.sessao}"
                    f" ok={sessao_fluxo.ok}"
                    f" arquivos_originais={sessao_fluxo.arquivos_originais}"
                )
            if nome_fluxo == "restart":
                typer.echo(
                    f"{rotulo} ok={resultado.ok}"
                    f" processos_restantes={resultado.processos_restantes}"
                    f" relay_parado={resultado.relay_parado}"
                )
            else:
                typer.echo(
                    f"{rotulo} ok={resultado.ok}"
                    f" processos_restantes={resultado.processos_restantes}"
                )
            if not resultado.ok:
                typer.echo(f"{rotulo} estado_preservado={arquivo_estado}")
    finally:
        trava.liberar()

    if json_saida:
        typer.echo(
            json.dumps({"ok": not falhou, "fluxos": saida}, ensure_ascii=True, sort_keys=True)
        )
    if falhou:
        raise typer.Exit(code=1)
