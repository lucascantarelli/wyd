"""Acao real dos comandos GM no cliente 7662: envia, confirma no log e salva a tela."""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path

from wyd_automacao.aplicacao.comando_gm import (
    aguardar_comando_gm,
    aguardar_recusa_gm,
    enviar_comando_gm,
    motivo_recusa_gm,
)
from wyd_automacao.aplicacao.fluxo_canal import salvar_tela_rotulada
from wyd_automacao.aplicacao.tempo import RelogioMedido
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.entrada import Entrada
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.log_servidor import LogServidor
from wyd_automacao.portas.relogio import Relogio
from wyd_automacao.portas.tela import Tela

ESPERA_COMANDO_GM_S = 6.0
ESPERA_RECUSA_GM_S = 6.0
ALVO_GOTO_PADRAO = "Aegis"


@dataclass(frozen=True, slots=True)
class ComandoGmCaptura:
    """Comando GM canonico e nome da tela de evidencia."""

    nome: str
    comando: str
    tela: str


COMANDOS_GM_CAPTURA: tuple[ComandoGmCaptura, ...] = (
    ComandoGmCaptura("set", "set hp 1", "06-gm-set"),
    ComandoGmCaptura("heal", "heal", "07-gm-heal"),
    ComandoGmCaptura("notice", "notice captura gm", "08-gm-notice"),
    ComandoGmCaptura("item", "item 3003 2", "09-gm-item"),
    ComandoGmCaptura("save", "save", "10-gm-save"),
    ComandoGmCaptura("goto", f"goto {ALVO_GOTO_PADRAO}", "11-gm-goto"),
)


def _executar_comando_gm(
    *,
    passo: ComandoGmCaptura,
    log_canal: LogServidor,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    arquivos: Arquivos,
    cron: RelogioMedido,
    handle: int,
    sessao_servidor: int,
    ev_dir: Path,
    salvar: bool,
    svg: list[str],
) -> bool:
    antes = len(log_canal.linhas())
    texto = enviar_comando_gm(
        janela=janela,
        entrada=entrada,
        relogio=cron,
        handle=handle,
        comando=passo.comando,
    )
    ok, linha = aguardar_comando_gm(
        ler_log=log_canal.linhas,
        desde=antes,
        sessao=sessao_servidor,
        comando=passo.nome,
        timeout_s=ESPERA_COMANDO_GM_S,
        cron=cron,
    )
    svg.append(f"gm_{passo.nome}_comando='{texto}'")
    svg.append(f"gm_{passo.nome}_ok={ok}")
    if ok:
        svg.append(f"gm_{passo.nome}_linha='{linha}'")
    else:
        svg.append(f"gm_{passo.nome}_motivo='sem confirmacao no log'")
    cron.dormir(0.5)
    salvar_tela_rotulada(
        tela=tela,
        janela=janela,
        relogio=cron,
        handle=handle,
        ev_dir=ev_dir,
        nome=passo.tela if ok else f"{passo.tela}-sem-confirmacao",
        salvar=salvar,
        arquivos=arquivos,
        svg=svg,
        rotulo=f"gm_{passo.nome}",
    )
    return ok


def executar_acao_gm_comandos(
    *,
    log_canal: LogServidor,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    arquivos: Arquivos,
    relogio: Relogio,
    handle: int,
    sessao_servidor: int,
    ev_dir: Path,
    salvar: bool,
    svg: list[str],
) -> bool:
    """Exercita set/heal/notice/item/save/goto no cliente e registra cada evidencia."""
    cron = RelogioMedido(relogio)
    todos_ok = True
    for passo in COMANDOS_GM_CAPTURA:
        ok = _executar_comando_gm(
            passo=passo,
            log_canal=log_canal,
            janela=janela,
            entrada=entrada,
            tela=tela,
            arquivos=arquivos,
            cron=cron,
            handle=handle,
            sessao_servidor=sessao_servidor,
            ev_dir=ev_dir,
            salvar=salvar,
            svg=svg,
        )
        todos_ok = todos_ok and ok
    svg.append(f"gm_comandos_ok={todos_ok}")
    return todos_ok


def executar_acao_gm_recusa(
    *,
    log_canal: LogServidor,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    arquivos: Arquivos,
    relogio: Relogio,
    handle: int,
    sessao_servidor: int,
    ev_dir: Path,
    salvar: bool,
    svg: list[str],
) -> bool:
    """Envia `/gm heal` e confirma a recusa (flag desligada ou conta sem papel)."""
    cron = RelogioMedido(relogio)
    antes = len(log_canal.linhas())
    texto = enviar_comando_gm(
        janela=janela,
        entrada=entrada,
        relogio=cron,
        handle=handle,
        comando="heal",
    )
    ok, linha = aguardar_recusa_gm(
        ler_log=log_canal.linhas,
        desde=antes,
        sessao=sessao_servidor,
        timeout_s=ESPERA_RECUSA_GM_S,
        cron=cron,
    )
    svg.append(f"gm_recusa_comando='{texto}'")
    svg.append(f"gm_recusa_ok={ok}")
    if ok:
        svg.append(f"gm_recusa_motivo='{motivo_recusa_gm(linha)}'")
        svg.append(f"gm_recusa_linha='{linha}'")
    else:
        svg.append("gm_recusa_motivo='sem confirmacao no log'")
    cron.dormir(0.5)
    salvar_tela_rotulada(
        tela=tela,
        janela=janela,
        relogio=cron,
        handle=handle,
        ev_dir=ev_dir,
        nome="06-gm-recusa" if ok else "06-gm-recusa-sem-confirmacao",
        salvar=salvar,
        arquivos=arquivos,
        svg=svg,
        rotulo="gm_recusa",
    )
    return ok
