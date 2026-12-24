import hashlib
import json
import re
from pathlib import Path

from wyd_automacao.adaptadores.relay import carregar_tabela_chaves
from wyd_automacao.dominio.originais import HASHES_ORIGINAIS
from wyd_automacao.dominio.relay import (
    TIPO_RESTART,
    acao_s2c,
    codificar_quadro,
    decodificar_quadro,
    descrever_direcao,
    descrever_inject,
    descrever_s2c_action,
    quadros_kill,
)

FIXTURES = Path(__file__).resolve().parents[1] / "fixtures"
LEGADO = Path(__file__).resolve().parents[2] / "client" / "comum" / "wyd-comum.ps1"


def test_hashes_originais_conferem_com_o_legado() -> None:
    texto = LEGADO.read_text(encoding="utf-8")
    for nome, constante in (
        ("WYD.exe", "WydHashClienteOriginal"),
        ("serverlist.bin", "WydHashServerlistOriginal"),
        ("sn.bin", "WydHashSnOriginal"),
    ):
        achado = re.search(rf"{constante}\s*=\s*'([0-9a-f]{{64}})'", texto)
        assert achado is not None, f"constante ausente no legado: {constante}"
        assert achado.group(1) == HASHES_ORIGINAIS[nome]


def test_relay_dominio_reproduz_vetores_do_legado() -> None:
    vetores = json.loads((FIXTURES / "relay-paridade-20261224.json").read_text(encoding="utf-8"))
    tabela = carregar_tabela_chaves()
    assert hashlib.sha256(bytes(tabela)).hexdigest() == vetores["key_table_sha256"]

    restart_wire = bytes.fromhex(vetores["restart"]["wire_hex"])
    info_restart = decodificar_quadro(restart_wire, tabela)
    assert info_restart is not None
    assert info_restart.tipo == TIPO_RESTART
    assert info_restart.identificador == 42
    assert info_restart.tick == 123456
    assert info_restart.claro.hex() == vetores["restart"]["plain_hex"]
    assert (
        codificar_quadro(
            tipo=TIPO_RESTART,
            identificador=42,
            tick=123456,
            corpo=b"",
            key_word=0x23,
            tabela=tabela,
        ).hex()
        == vetores["restart"]["wire_hex"]
    )
    assert descrever_direcao("C2S", info_restart) == vetores["log"]["direcao_restart"]

    action_wire = bytes.fromhex(vetores["action"]["wire_hex"])
    info_action = decodificar_quadro(action_wire, tabela)
    assert info_action is not None
    assert info_action.claro.hex() == vetores["action"]["plain_hex"]
    assert acao_s2c(info_action) == (
        vetores["action"]["pos_x"],
        vetores["action"]["pos_y"],
        vetores["action"]["effect"],
        vetores["action"]["speed"],
        vetores["action"]["target_x"],
        vetores["action"]["target_y"],
    )
    assert descrever_direcao("S2C", info_action) == vetores["log"]["direcao_action"]
    assert descrever_s2c_action(info_action) == vetores["log"]["s2c_action"]

    kill = vetores["kill"]
    ataque, remove = quadros_kill(kill["client_id"], kill["damage"], kill["key_word"], tabela)
    assert ataque.hex() == kill["attack_wire_hex"]
    assert remove.hex() == kill["remove_wire_hex"]
    info_ataque = decodificar_quadro(ataque, tabela)
    info_remove = decodificar_quadro(remove, tabela)
    assert info_ataque is not None
    assert info_remove is not None
    assert (
        descrever_inject("AttackOne-letal", ataque, info_ataque) == vetores["log"]["inject_attack"]
    )
    assert descrever_inject("RemoveMob-1", remove, info_remove) == vetores["log"]["inject_remove"]
