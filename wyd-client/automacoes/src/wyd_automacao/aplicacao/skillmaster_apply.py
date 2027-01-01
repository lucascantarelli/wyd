"""Envio do `ApplyBonus` tipo 2 pelo relay com o Skillmaster aberto."""

from __future__ import annotations

from pathlib import Path

from wyd_automacao.aplicacao.fluxo_canal import salvar_tela
from wyd_automacao.aplicacao.tempo import RelogioMedido
from wyd_automacao.dominio.skillmaster import (
    NpcSkillmaster,
    client_id_em_cena,
    parse_target,
)
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.controle_relay_fluxo import ControleRelayFluxo
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.log_servidor import LogServidor
from wyd_automacao.portas.tela import Tela

ESPERA_APLICAR_S = 5.0


def aplicar_bonus(
    *,
    npc: NpcSkillmaster,
    detail: int,
    rotulo: str,
    motivo_esperado: str,
    linha_loja: str,
    log_canal: LogServidor,
    controle_relay: ControleRelayFluxo,
    janela: Janela,
    tela: Tela,
    arquivos: Arquivos,
    relogio: RelogioMedido,
    handle: int,
    sessao_servidor: int,
    ev_dir: Path,
    salvar: bool,
    svg: list[str],
) -> bool:
    """Injeta `ApplyBonus` tipo 2 e exige a linha de sucesso ou de recusa no log."""
    target_id = parse_target(linha_loja)
    if target_id is None:
        svg.append(f"applybonus_{npc.chave}_{rotulo}=sem_target")
        return False
    linhas = log_canal.linhas()
    client_id = client_id_em_cena(linhas, sessao_servidor)
    antes = len(linhas)
    resultado = controle_relay.applybonus(detail, target_id, client_id)
    svg.append(
        f"applybonus_{npc.chave}_{rotulo}_envio=detail={detail} target={target_id}"
        f" client_id={client_id} ok={resultado.ok}"
    )
    if not resultado.ok:
        svg.append(f"applybonus_{npc.chave}_{rotulo}=falha_controle")
        return False
    linha = ""
    inicio = relogio.decorrido
    while relogio.decorrido - inicio < ESPERA_APLICAR_S:
        relogio.dormir(0.25)
        for candidata in log_canal.linhas()[antes:]:
            if "result=applybonus" in candidata and f"sessao={sessao_servidor}" in candidata:
                linha = candidata
                break
        if linha:
            break
    relogio.dormir(0.4)
    salvar_tela(
        tela=tela,
        janela=janela,
        relogio=relogio,
        handle=handle,
        ev_dir=ev_dir,
        nome=f"08-applybonus-{npc.chave}-{rotulo}",
        salvar=salvar,
        arquivos=arquivos,
    )
    if not linha:
        svg.append(f"applybonus_{npc.chave}_{rotulo}=sem_linha")
        return False
    svg.append(f"applybonus_{npc.chave}_{rotulo}_linha='{linha}'")
    if motivo_esperado:
        ok = "result=applybonus_recusado" in linha and f"motivo={motivo_esperado}" in linha
    else:
        ok = "result=applybonus " in linha
    svg.append(f"applybonus_{npc.chave}_{rotulo}_ok={ok}")
    return ok
