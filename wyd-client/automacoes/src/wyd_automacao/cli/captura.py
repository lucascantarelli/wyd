"""Comandos `captura status` e `captura recuperar`."""

from __future__ import annotations

import json
import os
import re
from contextlib import suppress
from pathlib import Path
from typing import Annotated

import typer

from wyd_automacao.adaptadores.apoio_troca_canal import ApoioTrocaCanalLocal
from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.adaptadores.captura import CapturaCliSistema
from wyd_automacao.adaptadores.config import ambiente
from wyd_automacao.adaptadores.config.credenciais import (
    CredenciaisAdminSistema,
    CredenciaisAmbienteSistema,
)
from wyd_automacao.adaptadores.controle_relay_fluxo import ControleRelayHttp
from wyd_automacao.adaptadores.guarda import GuardaSistema
from wyd_automacao.adaptadores.log_servidor import CAMINHO_PADRAO as LOG_SERVIDOR_PADRAO
from wyd_automacao.adaptadores.log_servidor import LogServidorSistema
from wyd_automacao.adaptadores.processo import ProcessosSistema
from wyd_automacao.adaptadores.relay_sistema import ControleRelaySistema
from wyd_automacao.adaptadores.relogio import RelogioSistema
from wyd_automacao.adaptadores.trava import TravaArquivo, TravaOcupadaError
from wyd_automacao.adaptadores.windows.entrada import EntradaWindows
from wyd_automacao.adaptadores.windows.janela import JanelaWindows
from wyd_automacao.adaptadores.windows.ocr_winrt import OcrWinRt
from wyd_automacao.adaptadores.windows.processo import ProcessosWindows
from wyd_automacao.adaptadores.windows.tela_mss import TelaMss
from wyd_automacao.aplicacao.fluxo_captura import (
    DependenciasCapturaMundo,
    executar_fluxo_captura,
)
from wyd_automacao.aplicacao.recuperacao import Recuperador
from wyd_automacao.aplicacao.recuperacao_sessao import RecuperadorSessao
from wyd_automacao.aplicacao.status import ARQUIVOS_DE_ESTADO, consultar_status_captura
from wyd_automacao.cli.execucao import adquirir_trava_execucao
from wyd_automacao.dominio.estado import interpretar_estado_execucao
from wyd_automacao.dominio.roteiro_captura import cenario_por_nome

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


@app.command("executar")
def executar(
    scenario: Annotated[str, typer.Option("--scenario", help="Cenario com roteiro automatico")],
    sessao: Annotated[str, typer.Option("--sessao", help="ID da sessao de captura")],
    client_dir: Annotated[
        Path | None, typer.Option("--client-dir", help="Diretorio do cliente 7662")
    ] = None,
    capture_root: Annotated[
        Path | None, typer.Option("--capture-root", help="Raiz das sessoes de captura")
    ] = None,
    evidencias_dir: Annotated[
        Path | None, typer.Option("--evidencias-dir", help="Diretorio de evidencias")
    ] = None,
    log_servidor: Annotated[
        str, typer.Option("--log-servidor", help="Log do servidor local")
    ] = LOG_SERVIDOR_PADRAO,
    log_servidor_canal2: Annotated[
        str | None, typer.Option("--log-servidor-canal2", help="Log do canal 2 (troca)")
    ] = None,
    listen: Annotated[
        str | None, typer.Option("--listen", help="Escuta do ECAP (WYD_CAPTURE_LISTEN)")
    ] = None,
    peer: Annotated[
        str | None, typer.Option("--peer", help="Canal real (WYD_CAPTURE_PEER)")
    ] = None,
    peer_canal2: Annotated[
        str | None, typer.Option("--peer-canal2", help="Canal real de destino (troca)")
    ] = None,
    health_url: Annotated[
        str | None, typer.Option("--health-url", help="Health do canal (WYD_CAPTURE_HEALTH_URL)")
    ] = None,
    relay_ctl: Annotated[
        str | None, typer.Option("--relay-ctl", help="Controle HTTP do relay dev-only")
    ] = None,
    canal: Annotated[int, typer.Option("--canal", help="Canal 1 ou 2")] = 1,
    slot: Annotated[int, typer.Option("--slot", help="Vaga do personagem (0..3)")] = 0,
    conta: Annotated[
        str, typer.Option("--conta", help="admin (WYD_ADMIN_ACCOUNTS) ou player (.env)")
    ] = "admin",
    credencial_invalida: Annotated[
        bool,
        typer.Option("--credencial-invalida", help="Envia senha sintetica invalida (recusa)"),
    ] = False,
    relogin_entrada: Annotated[
        str | None,
        typer.Option(
            "--relogin-entrada",
            help="Posicao x,y esperada na entrada do F-gm-relogin (padrao 2096,2096)",
        ),
    ] = None,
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
    """Executa um cenario de captura no cliente real, do login ao encerramento."""
    if os.name != "nt":
        typer.echo("captura executar exige Windows (adaptadores reais)", err=True)
        raise typer.Exit(code=1)
    try:
        cenario = cenario_por_nome(scenario)
    except ValueError as exc:
        raise typer.BadParameter(str(exc)) from None
    if not re.fullmatch(r"[A-Za-z0-9._-]+", sessao):
        raise typer.BadParameter("sessao invalida")
    if canal not in (1, 2):
        raise typer.BadParameter("canal deve ser 1 ou 2")
    if slot not in (0, 1, 2, 3):
        raise typer.BadParameter("slot deve ser 0..3")
    if conta not in ("admin", "player"):
        raise typer.BadParameter("conta deve ser admin ou player")
    entrada_relogin: tuple[int, int] | None = None
    if relogin_entrada is not None:
        partes = relogin_entrada.strip().split(",")
        if len(partes) != 2 or any(not re.fullmatch(r"-?\d+", parte.strip()) for parte in partes):
            raise typer.BadParameter("relogin-entrada deve ser x,y")
        entrada_relogin = (int(partes[0].strip()), int(partes[1].strip()))
    relogio = RelogioSistema()
    arquivos = ArquivosSistema()
    efetivo_client = client_dir or ambiente.client_dir_padrao()
    efetivo_capture = capture_root or ambiente.capture_root_padrao()
    ev = evidencias_dir or (ambiente.evidencias_root() / sessao)
    efetivo_listen = listen or os.environ.get("WYD_CAPTURE_LISTEN") or "127.0.0.2:8281"
    efetivo_peer = peer or os.environ.get("WYD_CAPTURE_PEER") or "127.0.0.1:8281"
    efetivo_peer_canal2 = peer_canal2 or os.environ.get("WYD_CAPTURE_PEER_CANAL2") or ""
    efetivo_health = (
        health_url or os.environ.get("WYD_CAPTURE_HEALTH_URL") or "http://127.0.0.1:7101/health"
    )
    efetivo_relay_ctl = (
        relay_ctl or os.environ.get("WYD_CAPTURE_RELAY_CTL") or "http://127.0.0.1:18291"
    )
    credenciais = CredenciaisAmbienteSistema(env_file=env_file).obter()
    admin = CredenciaisAdminSistema(env_file=env_file).obter_b() if conta == "admin" else None
    trava = adquirir_trava_execucao(json_saida=json_saida)
    guarda = GuardaSistema()
    deps = DependenciasCapturaMundo(
        sessao_id=sessao,
        cenario=cenario,
        client_dir=efetivo_client,
        capture_root=efetivo_capture,
        bin_dir=ambiente.bin_dir_padrao(),
        logs_dir=ambiente.logs_root(),
        originais_dir=ambiente.originais_root(),
        evidencias_dir=ev,
        credenciais_admin=admin,
        operador=operador,
        listen=efetivo_listen,
        peer=efetivo_peer,
        peer_canal2=efetivo_peer_canal2,
        canal=canal,
        slot=slot,
        credencial_invalida=credencial_invalida,
        salvar_evidencias=not sem_salvar_evidencias,
        relogin_entrada=entrada_relogin,
    )
    cred_efetiva = admin if admin is not None else credenciais
    try:
        guarda.iniciar(
            session_id=sessao,
            capture_root=efetivo_capture,
            client_dir=efetivo_client,
            bin_dir=ambiente.bin_dir_padrao(),
        )
        resultado = executar_fluxo_captura(
            deps=deps,
            captura=CapturaCliSistema(health_url=efetivo_health),
            credenciais=cred_efetiva,
            log_canal=LogServidorSistema(caminho=log_servidor),
            log_canal2=(
                LogServidorSistema(caminho=log_servidor_canal2) if log_servidor_canal2 else None
            ),
            processos=ProcessosWindows(),
            janela=JanelaWindows(),
            entrada=EntradaWindows(relogio=relogio),
            tela=TelaMss(),
            arquivos=arquivos,
            relogio=relogio,
            ocr=OcrWinRt(),
            controle_relay=ControleRelayHttp(efetivo_relay_ctl),
            abrir_apoio_troca_canal=ApoioTrocaCanalLocal,
        )
    finally:
        with suppress(Exception):
            guarda.parar(sessao)
        trava.liberar()
    if json_saida:
        typer.echo(
            json.dumps(
                {
                    "ok": resultado.ok,
                    "codigo_saida": resultado.codigo_saida,
                    "evidencias": str(resultado.evidencias),
                    "resumo": resultado.resumo,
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
