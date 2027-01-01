"""Protocolo puro do relay dev-only de Restart (quadros, kill e linhas de log)."""

from __future__ import annotations

import re
import struct
from collections.abc import Sequence
from dataclasses import dataclass

TAMANHO_MIN_QUADRO = 12
TAMANHO_MAX_QUADRO = 8192
TAMANHO_CABECALHO = 12
TAMANHO_TABELA_CHAVES = 512
TIPO_RESTART = 0x0289
TIPO_APPLYBONUS = 0x0277
TIPO_ACTION = 0x036C
TIPO_ATTACK_ONE = 925
TIPO_REMOVE_MOB = 357
TAMANHO_ACTION = 52

_MARCADOR_TABELA = "KEY_TABLE: [u8; 512] = ["
_CHAVE_HEX = re.compile(r"0x([0-9a-fA-F]{2})")


def tabela_chaves_de_rust(texto: str) -> tuple[int, ...]:
    """Extrai a KEY_TABLE de 512 bytes do fonte Rust gerado."""
    if _MARCADOR_TABELA not in texto:
        raise ValueError("KEY_TABLE ausente no texto")
    parte = texto.split(_MARCADOR_TABELA, 1)[1]
    if "];" not in parte:
        raise ValueError("KEY_TABLE sem fechamento")
    bloco = parte.split("];", 1)[0]
    valores = tuple(int(valor, 16) for valor in _CHAVE_HEX.findall(bloco))
    if len(valores) != TAMANHO_TABELA_CHAVES:
        raise ValueError(f"KEY_TABLE com {len(valores)} entradas")
    return valores


def _validar_tabela(tabela: Sequence[int], key_word: int) -> None:
    if len(tabela) != TAMANHO_TABELA_CHAVES:
        raise ValueError(f"tabela de chaves com {len(tabela)} entradas")
    if not 0 <= key_word <= 255:
        raise ValueError("key_word deve estar entre 0 e 255")


@dataclass(frozen=True, slots=True)
class QuadroDecodificado:
    """Quadro do protocolo ja decifrado, com cabecalho e bytes claros."""

    tamanho: int
    key_word: int
    tipo: int
    identificador: int
    tick: int
    claro: bytes


def _cifrar_em_local(quadro: bytearray, key_word: int, tabela: Sequence[int]) -> None:
    tamanho = len(quadro)
    quadro[2] = key_word
    inicio = tabela[key_word * 2]
    soma_cifrada = 0
    soma_clara = 0
    for deslocamento in range(0, tamanho - 4):
        indice = 4 + deslocamento
        claro = quadro[indice]
        transformacao = tabela[((inicio + deslocamento) % 256) * 2 + 1]
        modulo = indice & 3
        if modulo == 0:
            cifrado = (claro + ((transformacao << 1) & 255)) & 255
        elif modulo == 1:
            cifrado = (claro - (transformacao >> 3)) & 255
        elif modulo == 2:
            cifrado = (claro + ((transformacao << 2) & 255)) & 255
        else:
            cifrado = (claro - (transformacao >> 5)) & 255
        quadro[indice] = cifrado
        soma_cifrada = (soma_cifrada + cifrado) & 255
        soma_clara = (soma_clara + claro) & 255
    quadro[3] = (soma_cifrada - soma_clara) & 255


def codificar_quadro(
    *,
    tipo: int,
    identificador: int,
    tick: int,
    corpo: bytes,
    key_word: int,
    tabela: Sequence[int],
) -> bytes:
    """Monta e cifra um quadro no mesmo formato de `build_frame` do legado."""
    _validar_tabela(tabela, key_word)
    tamanho = TAMANHO_CABECALHO + len(corpo)
    if tamanho > 0xFFFF:
        raise ValueError("quadro grande demais para o cabecalho de 16 bits")
    quadro = bytearray(tamanho)
    struct.pack_into("<HBBHHI", quadro, 0, tamanho, key_word, 0, tipo, identificador, tick)
    quadro[TAMANHO_CABECALHO:] = corpo
    _cifrar_em_local(quadro, key_word, tabela)
    return bytes(quadro)


def decodificar_quadro(quadro: bytes, tabela: Sequence[int]) -> QuadroDecodificado | None:
    """Decifra um quadro completo; devolve None quando o tamanho nao confere."""
    if len(quadro) < TAMANHO_CABECALHO or len(tabela) != TAMANHO_TABELA_CHAVES:
        return None
    tamanho = struct.unpack_from("<H", quadro, 0)[0]
    if tamanho != len(quadro):
        return None
    key_word = quadro[2]
    inicio = tabela[key_word * 2]
    buf = bytearray(quadro)
    for deslocamento in range(0, tamanho - 4):
        indice = 4 + deslocamento
        cifrado = buf[indice]
        transformacao = tabela[((inicio + deslocamento) % 256) * 2 + 1]
        modulo = indice & 3
        if modulo == 0:
            claro = (cifrado - ((transformacao << 1) & 255)) & 255
        elif modulo == 1:
            claro = (cifrado + (transformacao >> 3)) & 255
        elif modulo == 2:
            claro = (cifrado - ((transformacao << 2) & 255)) & 255
        else:
            claro = (cifrado + (transformacao >> 5)) & 255
        buf[indice] = claro
    return QuadroDecodificado(
        tamanho=tamanho,
        key_word=key_word,
        tipo=struct.unpack_from("<H", buf, 4)[0],
        identificador=struct.unpack_from("<H", buf, 6)[0],
        tick=struct.unpack_from("<I", buf, 8)[0],
        claro=bytes(buf),
    )


def quadros_kill(
    client_id: int,
    damage: int,
    key_word: int,
    tabela: Sequence[int],
) -> tuple[bytes, bytes]:
    """Monta os quadros AttackOne letal e RemoveMob tipo 1 do controle `/kill`."""
    corpo_ataque = bytearray(56)
    struct.pack_into("<i", corpo_ataque, 4, 1000)
    struct.pack_into("<HHHH", corpo_ataque, 22, 2100, 2090, 2100, 2090)
    struct.pack_into("<H", corpo_ataque, 30, 9999)
    struct.pack_into("<H", corpo_ataque, 32, 0)
    corpo_ataque[34] = 4
    struct.pack_into("<i", corpo_ataque, 40, 0)
    struct.pack_into("<h", corpo_ataque, 44, 0)
    struct.pack_into("<h", corpo_ataque, 46, 0)
    struct.pack_into("<i", corpo_ataque, 48, int(client_id))
    struct.pack_into("<i", corpo_ataque, 52, int(damage))
    ataque = codificar_quadro(
        tipo=TIPO_ATTACK_ONE,
        identificador=30000,
        tick=0,
        corpo=bytes(corpo_ataque),
        key_word=key_word,
        tabela=tabela,
    )
    remove = codificar_quadro(
        tipo=TIPO_REMOVE_MOB,
        identificador=int(client_id),
        tick=0,
        corpo=struct.pack("<i", 1),
        key_word=key_word,
        tabela=tabela,
    )
    return ataque, remove


def quadro_applybonus(
    *,
    detail: int,
    target_id: int,
    client_id: int,
    key_word: int,
    tick: int,
    tabela: Sequence[int],
) -> bytes:
    """Monta o C2S `ApplyBonus` tipo 2 (skill) com o alvo do Skillmaster."""
    corpo = struct.pack("<hhH", 2, int(detail), int(target_id))
    return codificar_quadro(
        tipo=TIPO_APPLYBONUS,
        identificador=int(client_id),
        tick=tick,
        corpo=corpo,
        key_word=key_word,
        tabela=tabela,
    )


def acao_s2c(info: QuadroDecodificado) -> tuple[int, int, int, int, int, int] | None:
    """Extrai posicao/efeito/velocidade/alvo de um `Action` S2C de 52 bytes."""
    if info.tipo != TIPO_ACTION or info.tamanho != TAMANHO_ACTION:
        return None
    pos_x, pos_y, efeito, velocidade = struct.unpack_from("<hhii", info.claro, 12)
    alvo_x, alvo_y = struct.unpack_from("<hh", info.claro, 48)
    return pos_x, pos_y, efeito, velocidade, alvo_x, alvo_y


def descrever_direcao(direcao: str, info: QuadroDecodificado) -> str:
    """Linha de log de um quadro encaminhado, igual a do relay legado."""
    return (
        f"{direcao} type=0x{info.tipo:04x} id={info.identificador} size={info.tamanho}"
        f" kw=0x{info.key_word:02x} tick={info.tick}"
    )


def descrever_inject(rotulo: str, quadro: bytes, info: QuadroDecodificado) -> str:
    """Linha de log de um quadro injetado pelo `/kill`."""
    return (
        f"INJECT {rotulo} wire={quadro.hex()} type=0x{info.tipo:04x}"
        f" id={info.identificador} size={info.tamanho} kw=0x{info.key_word:02x}"
    )


def descrever_s2c_action(info: QuadroDecodificado) -> str | None:
    """Linha `S2C_ACTION ...` ou None quando o quadro nao e o Action esperado."""
    acao = acao_s2c(info)
    if acao is None:
        return None
    pos_x, pos_y, efeito, velocidade, alvo_x, alvo_y = acao
    return (
        f"S2C_ACTION pos_x={pos_x} pos_y={pos_y} effect={efeito} speed={velocidade}"
        f" target_x={alvo_x} target_y={alvo_y}"
    )
