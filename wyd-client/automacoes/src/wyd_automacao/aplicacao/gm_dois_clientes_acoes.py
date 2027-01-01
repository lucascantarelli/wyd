"""Abertura de cliente e acoes GM do fluxo de dois clientes."""

from __future__ import annotations

from pathlib import Path

from wyd_automacao.aplicacao.comando_gm import (
    aguardar_comando_gm,
    aguardar_teleporte_gm,
    enviar_comando_gm,
)
from wyd_automacao.aplicacao.fluxo_canal import (
    abrir_cliente,
    entrar_personagem,
    executar_login_canal,
    salvar_tela,
    selecionar_servidor,
)
from wyd_automacao.aplicacao.gm_dois_clientes_apoio import (
    DESTINO_B,
    ESPERA_GM_S,
    ESPERA_GOTO_S,
    MODELO_X_SLOT0,
    TEXTO_NOTICE,
    DependenciasGmDoisClientes,
)
from wyd_automacao.aplicacao.launcher import ProcessoJanela
from wyd_automacao.aplicacao.tempo import RelogioMedido
from wyd_automacao.dominio.login import Credenciais
from wyd_automacao.dominio.sessao import SessaoCaptura
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.captura import Captura
from wyd_automacao.portas.entrada import Entrada
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.log_servidor import LogServidor
from wyd_automacao.portas.processo import Processos
from wyd_automacao.portas.tela import Tela


def abrir_e_entrar(
    *,
    deps: DependenciasGmDoisClientes,
    captura: Captura,
    credenciais: Credenciais,
    log_canal: LogServidor,
    processos: Processos,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    arquivos: Arquivos,
    cron: RelogioMedido,
    sessao: SessaoCaptura,
    client_dir: Path,
    ev_dir: Path,
    rotulo: str,
    svg: list[str],
) -> tuple[ProcessoJanela, ProcessoJanela, int]:
    launcher, wyd = abrir_cliente(
        processos=processos,
        janela=janela,
        entrada=entrada,
        tela=tela,
        arquivos=arquivos,
        relogio=cron,
        client_dir=client_dir,
        ev_dir=ev_dir,
        salvar=deps.salvar_evidencias,
    )
    handle = wyd.handle
    selecionar_servidor(janela=janela, entrada=entrada, relogio=cron, handle=handle, canal=1)
    salvar_tela(
        tela=tela,
        janela=janela,
        relogio=cron,
        handle=handle,
        ev_dir=ev_dir,
        nome="03-login",
        salvar=deps.salvar_evidencias,
        arquivos=arquivos,
    )
    executar_login_canal(
        janela=janela,
        entrada=entrada,
        tela=tela,
        relogio=cron,
        arquivos=arquivos,
        captura=captura,
        sessao=sessao,
        bin_dir=deps.bin_dir,
        handle=handle,
        ev_dir=ev_dir,
        salvar=deps.salvar_evidencias,
        credenciais=credenciais,
        ler_log=log_canal.linhas,
    )
    res = entrar_personagem(
        janela=janela,
        entrada=entrada,
        tela=tela,
        relogio=cron,
        arquivos=arquivos,
        captura=captura,
        sessao=sessao,
        bin_dir=deps.bin_dir,
        handle=handle,
        slot=0,
        modelo_x=MODELO_X_SLOT0,
        ev_dir=ev_dir,
        salvar=deps.salvar_evidencias,
        ler_log=log_canal.linhas,
    )
    svg.append(f"{rotulo}_em_cena='{res.linha_em_cena}'")
    return launcher, wyd, res.sessao_servidor


def _executar_gm(
    *,
    log_canal: LogServidor,
    janela: Janela,
    entrada: Entrada,
    cron: RelogioMedido,
    handle: int,
    sessao: int,
    comando: str,
    prefixo: str,
    svg: list[str],
    destino: tuple[int, int] | None = None,
    timeout_s: float = ESPERA_GM_S,
) -> tuple[bool, str]:
    antes = len(log_canal.linhas())
    texto = enviar_comando_gm(
        janela=janela,
        entrada=entrada,
        relogio=cron,
        handle=handle,
        comando=comando,
    )
    nome = comando.split(maxsplit=1)[0]
    if destino is None:
        ok, linha = aguardar_comando_gm(
            ler_log=log_canal.linhas,
            desde=antes,
            sessao=sessao,
            comando=nome,
            timeout_s=timeout_s,
            cron=cron,
        )
    else:
        ok, linha = aguardar_teleporte_gm(
            ler_log=log_canal.linhas,
            desde=antes,
            sessao=sessao,
            x=destino[0],
            y=destino[1],
            timeout_s=timeout_s,
            cron=cron,
            comando=nome,
        )
    svg.extend((f"{prefixo}_comando='{texto}'", f"{prefixo}_ok={ok}", f"{prefixo}_linha='{linha}'"))
    return ok, linha


def mover_b(
    *,
    log_canal: LogServidor,
    janela: Janela,
    entrada: Entrada,
    cron: RelogioMedido,
    handle_b: int,
    sessao_b: int,
    svg: list[str],
) -> tuple[bool, str]:
    x, y = DESTINO_B
    return _executar_gm(
        log_canal=log_canal,
        janela=janela,
        entrada=entrada,
        cron=cron,
        handle=handle_b,
        sessao=sessao_b,
        comando=f"move {x},{y}",
        prefixo="b_move",
        svg=svg,
        destino=DESTINO_B,
    )


def avisar_notice(
    *,
    log_canal: LogServidor,
    janela: Janela,
    entrada: Entrada,
    cron: RelogioMedido,
    handle_a: int,
    sessao_a: int,
    svg: list[str],
) -> tuple[bool, str]:
    return _executar_gm(
        log_canal=log_canal,
        janela=janela,
        entrada=entrada,
        cron=cron,
        handle=handle_a,
        sessao=sessao_a,
        comando=f"notice {TEXTO_NOTICE}",
        prefixo="a_notice",
        svg=svg,
    )


def goto_alvo_b(
    *,
    log_canal: LogServidor,
    janela: Janela,
    entrada: Entrada,
    cron: RelogioMedido,
    handle_a: int,
    sessao_a: int,
    alvo_b: str,
    svg: list[str],
) -> tuple[bool, str]:
    return _executar_gm(
        log_canal=log_canal,
        janela=janela,
        entrada=entrada,
        cron=cron,
        handle=handle_a,
        sessao=sessao_a,
        comando=f"goto {alvo_b}",
        prefixo="a_goto",
        svg=svg,
        destino=DESTINO_B,
        timeout_s=ESPERA_GOTO_S,
    )
