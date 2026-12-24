"""Comandos `login fluxo`, `login testar` e `login simular-demora`."""

from __future__ import annotations

import json
import os
import re
from datetime import datetime
from pathlib import Path
from typing import Annotated

import typer

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.adaptadores.captura import CapturaCliSistema
from wyd_automacao.adaptadores.config import ambiente
from wyd_automacao.adaptadores.config.credenciais import CredenciaisAmbienteSistema
from wyd_automacao.adaptadores.log_servidor import CAMINHO_PADRAO as LOG_SERVIDOR_PADRAO
from wyd_automacao.adaptadores.log_servidor import LogServidorSistema
from wyd_automacao.adaptadores.relogio import RelogioSistema
from wyd_automacao.adaptadores.simulacao_login import SimuladorLogin
from wyd_automacao.adaptadores.windows.entrada import EntradaWindows
from wyd_automacao.adaptadores.windows.janela import JanelaWindows
from wyd_automacao.adaptadores.windows.ocr_winrt import OcrWinRt
from wyd_automacao.adaptadores.windows.processo import ProcessosWindows
from wyd_automacao.adaptadores.windows.tela_mss import TelaMss
from wyd_automacao.aplicacao.fluxo_login import (
    ETAPAS,
    DependenciasFluxoLogin,
    executar_fluxo_login,
)
from wyd_automacao.aplicacao.testes_login import (
    executar_simulacao_retry,
    executar_suite_login,
)
from wyd_automacao.dominio.login import (
    normalizar_conjunto,
    validar_troca_pin,
)
from wyd_automacao.dominio.relatorio import linha_console, resumo_console

TITULO_LOGIN_SINTETICO = "Testes sinteticos do fluxo de login - cliente WYD 7662 (dubles)"

app = typer.Typer(
    name="login",
    help="Fluxo real de login (F6) e suite sintetica/retry com dubles de UI/OCR/relogio.",
    no_args_is_help=True,
)


def _stamp(relogio: RelogioSistema) -> str:
    agora = relogio.agora_utc()
    instante = datetime.fromisoformat(agora.replace("Z", "+00:00"))
    return instante.strftime("%Y%m%d-%H%M%S")


@app.command("fluxo")
def fluxo(
    ate: Annotated[
        str,
        typer.Option("--ate", help="selecao-servidor, login, pin ou personagens"),
    ] = "personagens",
    sessao: Annotated[str, typer.Option("--sessao", help="ID da sessao de captura")] = "",
    scenario: Annotated[str, typer.Option("--scenario", help="Cenario da ficha")] = "F-login",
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
        str, typer.Option("--log-servidor", help="Log do servidor no WSL ou arquivo local")
    ] = LOG_SERVIDOR_PADRAO,
    sem_salvar_evidencias: Annotated[
        bool, typer.Option("--sem-salvar-evidencias", help="Nao salva PNGs de evidencia")
    ] = False,
    json_saida: Annotated[bool, typer.Option("--json", help="Saida legivel por maquina")] = False,
) -> None:
    """Executa o fluxo real de login (launcher -> personagens) no Windows."""
    if ate not in ETAPAS:
        raise typer.BadParameter("ate deve ser selecao-servidor, login, pin ou personagens")
    if not re.fullmatch(r"[A-Za-z0-9._-]+", scenario):
        raise typer.BadParameter("scenario invalido")
    if sessao and not re.fullmatch(r"[A-Za-z0-9._-]+", sessao):
        raise typer.BadParameter("sessao invalida")
    if os.name != "nt":
        typer.echo("login fluxo exige Windows (adaptadores reais)", err=True)
        raise typer.Exit(code=1)
    relogio = RelogioSistema()
    arquivos = ArquivosSistema()
    carimbo = _stamp(relogio)
    sessao_id = sessao or f"auto-login-{carimbo}"
    evidencias = evidencias_dir or (ambiente.evidencias_root() / f"fluxo-login-{carimbo}")
    deps = DependenciasFluxoLogin(
        sessao_id=sessao_id,
        ate=ate,
        scenario=scenario,
        client_dir=client_dir or ambiente.client_dir_padrao(),
        capture_root=capture_root or ambiente.capture_root_padrao(),
        evidencias_dir=evidencias,
        bin_dir=ambiente.bin_dir_padrao(),
        logs_dir=ambiente.logs_root(),
        originais_dir=ambiente.originais_root(),
        salvar_evidencias=not sem_salvar_evidencias,
    )
    resultado = executar_fluxo_login(
        deps=deps,
        captura=CapturaCliSistema(),
        credenciais=CredenciaisAmbienteSistema(),
        log_servidor=LogServidorSistema(caminho=log_servidor),
        processos=ProcessosWindows(),
        janela=JanelaWindows(),
        entrada=EntradaWindows(relogio=relogio),
        tela=TelaMss(),
        ocr=OcrWinRt(),
        arquivos=arquivos,
        relogio=relogio,
    )
    if json_saida:
        dados = {
            "ok": resultado.ok,
            "codigo_saida": resultado.codigo_saida,
            "evidencias": str(resultado.evidencias),
            "resumo": resultado.resumo,
        }
        typer.echo(json.dumps(dados, ensure_ascii=True, sort_keys=True))
    else:
        for linha in resultado.linhas:
            typer.echo(linha)
    if resultado.codigo_saida != 0:
        raise typer.Exit(code=resultado.codigo_saida)


@app.command("testar")
def testar(
    conjunto: Annotated[
        str,
        typer.Option("--conjunto", help="todos, ui, recusas, pin ou criacao"),
    ] = "todos",
    troca_pin: Annotated[
        bool, typer.Option("--troca-pin", help="Inclui PIN-09/10 (exige pin ou todos)")
    ] = False,
    json_saida: Annotated[bool, typer.Option("--json", help="Saida legivel por maquina")] = False,
) -> None:
    """Roda a suite sintetica de login com dubles de UI/OCR/relogio."""
    try:
        conjunto_norm = normalizar_conjunto(conjunto)
        validar_troca_pin(conjunto_norm, troca_pin)
    except ValueError as exc:
        raise typer.BadParameter(str(exc)) from None
    arquivos = ArquivosSistema()
    relogio = RelogioSistema()
    saida_dir = ambiente.evidencias_root() / f"testes-login-sim-{_stamp(relogio)}"
    simulador = SimuladorLogin(evidencias_dir=str(saida_dir))
    resultado = executar_suite_login(
        interface=simulador,
        executor=simulador,
        arquivos=arquivos,
        relogio=simulador,
        conjunto=conjunto_norm,
        troca_pin=troca_pin,
        saida_dir=saida_dir,
        titulo=TITULO_LOGIN_SINTETICO,
    )
    resumo = resultado.resumo
    if json_saida:
        dados = {
            "ok": resumo.exit_code == 0,
            "sintetico": True,
            "conjunto": resultado.conjunto,
            "troca_pin": resultado.troca_pin,
            "total": resumo.total,
            "passou": resumo.passou,
            "falhou": resumo.falhou,
            "limite": resumo.limite,
            "bloqueado": resumo.bloqueado,
            "nao_executado": resumo.nao_executado,
            "relatorio": str(resultado.relatorio),
            "evidencias": str(resultado.evidencias),
        }
        typer.echo(json.dumps(dados, ensure_ascii=True, sort_keys=True))
    else:
        for item in resultado.resultados:
            typer.echo(linha_console(item))
        typer.echo("")
        typer.echo(resumo_console(resumo))
        typer.echo(f"RELATORIO {resultado.relatorio}")
        typer.echo(f"EVIDENCIAS {resultado.evidencias}")
    if resumo.exit_code != 0:
        raise typer.Exit(code=resumo.exit_code)


@app.command("simular-demora")
def simular_demora(
    atraso_ms: Annotated[int, typer.Option("--atraso-ms", min=0)] = 3000,
    atraso_controle_ms: Annotated[int, typer.Option("--atraso-controle-ms", min=0)] = 300,
    json_saida: Annotated[bool, typer.Option("--json", help="Saida legivel por maquina")] = False,
) -> None:
    """Simula atraso de status/proxying e confere o retry de credenciais."""
    arquivos = ArquivosSistema()
    relogio = RelogioSistema()
    saida_dir = ambiente.evidencias_root() / f"retry-login-sim-{_stamp(relogio)}"
    simulador = SimuladorLogin(evidencias_dir=str(saida_dir))
    resultado = executar_simulacao_retry(
        interface=simulador,
        relogio=simulador,
        cenario=simulador,
        arquivos=arquivos,
        atraso_ms=atraso_ms,
        atraso_controle_ms=atraso_controle_ms,
        evidencias_dir=saida_dir,
    )
    if json_saida:
        dados = {
            "ok": resultado.ok,
            "sintetico": True,
            "relatorio": str(resultado.relatorio),
            "evidencias": str(resultado.evidencias),
            "cenarios": [
                {
                    "nome": item.nome,
                    "atraso_ms": item.atraso_ms,
                    "status": "PASS" if item.ok else "FALHA",
                    "marcas": list(item.marcas),
                    "envios": item.envios,
                    "cliques": item.cliques,
                    "total_ms": item.total_ms,
                }
                for item in resultado.cenarios
            ],
        }
        typer.echo(json.dumps(dados, ensure_ascii=True, sort_keys=True))
    else:
        for item in resultado.cenarios:
            typer.echo(item.linha_console())
        typer.echo(f"RELATORIO {resultado.relatorio}")
        typer.echo(f"EVIDENCIAS {resultado.evidencias}")
    if not resultado.ok:
        raise typer.Exit(code=1)
