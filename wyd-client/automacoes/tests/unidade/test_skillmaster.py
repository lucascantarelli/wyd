from __future__ import annotations

from wyd_automacao.aplicacao.fluxo_skillmaster import _OFFSETS_CLIQUE
from wyd_automacao.dominio.skillmaster import (
    DESTINO_OFFSET,
    NPC_SKILLMASTER_CLIENTE,
    SKILLMASTERS_ARMIA,
    ponto_do_npc,
    posicao_destino,
)


def test_quatro_skillmasters_reais_em_armia() -> None:
    assert [npc.chave for npc in SKILLMASTERS_ARMIA] == ["foema", "bm", "huntress", "tk"]
    for npc in SKILLMASTERS_ARMIA:
        assert npc.posicao[1] > 2059
        assert npc.npc_id in (30, 152, 374, 2786)


def test_ponto_do_npc_calibrado_no_destino_do_npc() -> None:
    npc = SKILLMASTERS_ARMIA[-1]
    destino = posicao_destino(npc)
    assert destino == (npc.posicao[0], npc.posicao[1] + DESTINO_OFFSET)
    ponto = ponto_do_npc(*destino, destino=destino, ajuste_x=0, ajuste_y=0)
    assert ponto == NPC_SKILLMASTER_CLIENTE


def test_ponto_do_npc_acompanha_deslocamento_do_personagem() -> None:
    npc = SKILLMASTERS_ARMIA[0]
    destino = posicao_destino(npc)
    x, y = destino
    assert (
        ponto_do_npc(x + 1, y, destino=destino, ajuste_x=0, ajuste_y=0)[0]
        < NPC_SKILLMASTER_CLIENTE[0]
    )
    norte = (npc.posicao[0], npc.posicao[1] - 3)
    assert ponto_do_npc(*norte, destino=destino, ajuste_x=0, ajuste_y=0) != (
        NPC_SKILLMASTER_CLIENTE
    )


def test_primeiro_clique_fica_no_corpo_do_npc() -> None:
    assert _OFFSETS_CLIQUE[0] == (0, 0)
