"""Acao real dos Skillmasters de Armia: abrir os 4 NPCs e exercitar ApplyBonus tipo 2."""

from __future__ import annotations

from pathlib import Path

from wyd_automacao.aplicacao.comando_gm import aguardar_teleporte_gm, enviar_comando_gm
from wyd_automacao.aplicacao.fluxo_canal import salvar_tela
from wyd_automacao.aplicacao.skillmaster_apply import aplicar_bonus
from wyd_automacao.aplicacao.tempo import RelogioMedido
from wyd_automacao.aplicacao.ui import clicar_cliente, focar
from wyd_automacao.dominio.skillmaster import (
    SKILLMASTERS_ARMIA,
    NpcSkillmaster,
    ponto_do_npc,
    posicao_destino,
    posicoes_abordagem,
)
from wyd_automacao.dominio.teleporte import ultima_posicao_vis
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.controle_relay_fluxo import ControleRelayFluxo
from wyd_automacao.portas.entrada import Entrada
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.log_servidor import LogServidor
from wyd_automacao.portas.relogio import Relogio
from wyd_automacao.portas.tela import Tela

ESPERA_TELEPORTE_GM_S = 10.0
_OFFSETS_CLIQUE = (
    (0, 0),
    (-8, -8),
    (8, -8),
    (-8, 6),
    (8, 6),
    (0, -16),
    (0, 14),
)


def _linha_loja_skillmaster(linhas: tuple[str, ...], desde: int, sessao_servidor: int) -> str:
    for linha in linhas[desde:]:
        if (
            "result=loja_aberta" in linha
            and f"sessao={sessao_servidor}" in linha
            and "merchant=19" in linha
            and "shop_type=3" in linha
        ):
            return linha
    return ""


def _teleportar(
    *,
    log_canal: LogServidor,
    janela: Janela,
    entrada: Entrada,
    relogio: RelogioMedido,
    handle: int,
    sessao_servidor: int,
    destino: tuple[int, int],
    registrar: bool,
    svg: list[str],
) -> bool:
    """Envia `/gm move x,y` e espera a confirmacao no log do canal."""
    x, y = destino
    antes = len(log_canal.linhas())
    texto = enviar_comando_gm(
        janela=janela,
        entrada=entrada,
        relogio=relogio,
        handle=handle,
        comando=f"move {x},{y}",
    )
    if registrar:
        svg.append(f"gm_comando='{texto}'")
    ok, linha = aguardar_teleporte_gm(
        ler_log=lambda: log_canal.linhas(),
        desde=antes,
        sessao=sessao_servidor,
        x=x,
        y=y,
        timeout_s=ESPERA_TELEPORTE_GM_S,
        cron=relogio,
    )
    if registrar:
        svg.append(f"gm_teleport_ok={ok}")
        if ok:
            svg.append(f"gm_teleport_linha='{linha}'")
        else:
            svg.append("gm_teleport_motivo='sem confirmacao no log'")
    return ok


def _abrir_npc(
    *,
    npc: NpcSkillmaster,
    log_canal: LogServidor,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    arquivos: Arquivos,
    relogio: RelogioMedido,
    handle: int,
    sessao_servidor: int,
    ev_dir: Path,
    salvar: bool,
    svg: list[str],
) -> str:
    base_calibracao = posicao_destino(npc)
    linha_loja = ""
    for indice_destino, destino in enumerate(posicoes_abordagem(npc)):
        if not _teleportar(
            log_canal=log_canal,
            janela=janela,
            entrada=entrada,
            relogio=relogio,
            handle=handle,
            sessao_servidor=sessao_servidor,
            destino=destino,
            registrar=indice_destino == 0,
            svg=svg,
        ):
            continue
        posicao = ultima_posicao_vis(log_canal.linhas(), sessao_servidor)
        x, y = (posicao.x, posicao.y) if posicao.ok else destino
        svg.append(f"skillmaster_{npc.chave}_pos={x},{y}")
        for ajuste_x, ajuste_y in _OFFSETS_CLIQUE:
            px, py = ponto_do_npc(
                x, y, destino=base_calibracao, ajuste_x=ajuste_x, ajuste_y=ajuste_y
            )
            antes = len(log_canal.linhas())
            focar(janela, relogio, handle)
            clicar_cliente(janela, entrada, handle, px, py)
            inicio = relogio.decorrido
            while relogio.decorrido - inicio < 1.2:
                relogio.dormir(0.2)
                linha_loja = _linha_loja_skillmaster(log_canal.linhas(), antes, sessao_servidor)
                if linha_loja:
                    break
            if linha_loja:
                svg.append(f"skillmaster_{npc.chave}_destino={x},{y}")
                svg.append(f"skillmaster_{npc.chave}_clique={px},{py}")
                break
        if linha_loja:
            break
    svg.append(f"skillmaster_{npc.chave}_aberto={bool(linha_loja)}")
    salvar_tela(
        tela=tela,
        janela=janela,
        relogio=relogio,
        handle=handle,
        ev_dir=ev_dir,
        nome=f"07-skillmaster-{npc.chave}-" + ("janela" if linha_loja else "sem-janela"),
        salvar=salvar,
        arquivos=arquivos,
    )
    if linha_loja:
        svg.append(f"skillmaster_{npc.chave}_loja='{linha_loja}'")
    return linha_loja


def _executar_npc(
    *,
    npc: NpcSkillmaster,
    log_canal: LogServidor,
    controle_relay: ControleRelayFluxo,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    arquivos: Arquivos,
    relogio: RelogioMedido,
    handle: int,
    sessao_servidor: int,
    ev_dir: Path,
    salvar: bool,
    svg: list[str],
) -> bool:
    linha_loja = _abrir_npc(
        npc=npc,
        log_canal=log_canal,
        janela=janela,
        entrada=entrada,
        tela=tela,
        arquivos=arquivos,
        relogio=relogio,
        handle=handle,
        sessao_servidor=sessao_servidor,
        ev_dir=ev_dir,
        salvar=salvar,
        svg=svg,
    )
    if not linha_loja:
        return False
    tentativas = [("classe_diferente", "classe_diferente")]
    if npc.classe == 0:
        tentativas = [("sucesso", ""), ("recusa_ja_aprendida", "ja_aprendida")]
    ok = True
    for rotulo, motivo_esperado in tentativas:
        ok = (
            aplicar_bonus(
                npc=npc,
                detail=npc.detalhe_classe,
                rotulo=rotulo,
                motivo_esperado=motivo_esperado,
                linha_loja=linha_loja,
                log_canal=log_canal,
                controle_relay=controle_relay,
                janela=janela,
                tela=tela,
                arquivos=arquivos,
                relogio=relogio,
                handle=handle,
                sessao_servidor=sessao_servidor,
                ev_dir=ev_dir,
                salvar=salvar,
                svg=svg,
            )
            and ok
        )
    focar(janela, relogio, handle)
    entrada.tecla("ESC")
    relogio.dormir(0.6)
    return ok


def executar_acao_skillmaster(
    *,
    log_canal: LogServidor,
    controle_relay: ControleRelayFluxo | None,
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
    """Abre cada Skillmaster real de Armia e exercita ApplyBonus tipo 2."""
    if controle_relay is None:
        svg.append("applybonus=sem_controle_relay")
        return False
    cron = RelogioMedido(relogio)
    ok = True
    for npc in SKILLMASTERS_ARMIA:
        if npc.classe == 0 and not ok:
            svg.append("skillmaster_tk_pulado=falhas_anteriores")
            continue
        ok = (
            _executar_npc(
                npc=npc,
                log_canal=log_canal,
                controle_relay=controle_relay,
                janela=janela,
                entrada=entrada,
                tela=tela,
                arquivos=arquivos,
                relogio=cron,
                handle=handle,
                sessao_servidor=sessao_servidor,
                ev_dir=ev_dir,
                salvar=salvar,
                svg=svg,
            )
            and ok
        )
    return ok
