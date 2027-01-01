"""Codec e conferencia pura dos arquivos `serverlist.bin`/`sn.bin` do cliente 7662."""

from __future__ import annotations

from dataclasses import dataclass

from wyd_automacao.dominio.canais_portal import CHANNEL_COUNT, GROUP_COUNT, EsperadoCanais

OBFUSCATION_KEY: tuple[int, ...] = (
    0xA4,
    0xA1,
    0xA4,
    0xA4,
    0xA4,
    0xA7,
    0xA4,
    0xA9,
    0xA4,
    0xB1,
    0xA4,
    0xB2,
    0xA4,
    0xB5,
    0xA4,
    0xB7,
    0xA4,
    0xB8,
    0xA4,
    0xBA,
    0xA4,
    0xBB,
    0xA4,
    0xBC,
    0xA4,
    0xBD,
    0xA4,
    0xBE,
    0xA4,
    0xBF,
    0xA4,
    0xC1,
    0xA4,
    0xC3,
    0xA4,
    0xC5,
    0xA4,
    0xC7,
    0xA4,
    0xCB,
    0xA4,
    0xCC,
    0xA4,
    0xD0,
    0xA4,
    0xD1,
    0xA4,
    0xD3,
    0xA4,
    0xBF,
    0xA4,
    0xC4,
    0xA4,
    0xD3,
    0xA4,
    0xC7,
    0xA4,
    0xCC,
    0xB0,
    0xA1,
    0xB3,
    0xAA,
    0xB4,
    0xD9,
)
ADDR_LEN = 64
HOST_CANAL2_TROCA = "127.0.0.3"
SERVERLIST_SIZE = GROUP_COUNT * CHANNEL_COUNT * ADDR_LEN
SN_SIZE = 143
SN_SLOTS = 11
NAME_LEN = 9
COUNTER_OFFSET = 99


@dataclass(frozen=True, slots=True)
class SnLido:
    """Conteudo estruturado do `sn.bin`."""

    first_byte: int
    names: tuple[str, ...]
    counters: tuple[int, ...]


def decodificar_serverlist(conteudo: bytes) -> dict[tuple[int, int], str]:
    """Decodifica a grade 10x11 de `serverlist.bin`."""
    if len(conteudo) != SERVERLIST_SIZE:
        raise ValueError(f"serverlist.bin com {len(conteudo)} bytes; esperado {SERVERLIST_SIZE}")
    grade: dict[tuple[int, int], str] = {}
    for grupo in range(GROUP_COUNT):
        for canal in range(CHANNEL_COUNT):
            slot = (grupo * CHANNEL_COUNT + canal) * ADDR_LEN
            celula = bytes(
                (conteudo[slot + i] - OBFUSCATION_KEY[ADDR_LEN - 1 - i]) & 0xFF
                for i in range(ADDR_LEN)
            )
            texto = celula.split(b"\x00", 1)[0].decode("utf-8", errors="replace")
            if texto:
                grade[(grupo, canal)] = texto
    return grade


def conferir_serverlist(conteudo: bytes, esperado: EsperadoCanais) -> tuple[str, ...]:
    """Compara `serverlist.bin` celula a celula com o portal."""
    try:
        atual = decodificar_serverlist(conteudo)
    except ValueError as exc:
        return (str(exc),)
    mapa = esperado.mapa()
    erros: list[str] = []
    for grupo in range(GROUP_COUNT):
        for canal in range(CHANNEL_COUNT):
            achado = atual.get((grupo, canal), "")
            esperado_texto = mapa.get((grupo, canal), "")
            if achado != esperado_texto:
                erros.append(
                    f"serverlist.bin grupo {grupo} canal {canal}: {achado!r} != {esperado_texto!r}"
                )
    return tuple(erros)


def decodificar_sn(conteudo: bytes) -> SnLido:
    """Decodifica nomes e contadores do `sn.bin`."""
    if len(conteudo) != SN_SIZE:
        raise ValueError(f"sn.bin com {len(conteudo)} bytes; esperado {SN_SIZE}")
    nomes = []
    for slot in range(SN_SLOTS):
        inicio = slot * NAME_LEN
        nomes.append(
            conteudo[inicio : inicio + NAME_LEN]
            .split(b"\x00", 1)[0]
            .decode("utf-8", errors="replace")
        )
    contadores = []
    for slot in range(SN_SLOTS):
        inicio = COUNTER_OFFSET + slot * 4
        contadores.append(int.from_bytes(conteudo[inicio : inicio + 4], "little", signed=True))
    return SnLido(conteudo[0], tuple(nomes), tuple(contadores))


def sn_esperado(anterior: bytes | None, grupos: tuple[int, ...]) -> bytes:
    """Monta o `sn.bin` que o sync deve produzir, preservando nomes existentes."""
    prev: SnLido | None = None
    if anterior is not None:
        try:
            prev = decodificar_sn(anterior)
        except ValueError:
            prev = None
    buf = bytearray(SN_SIZE)
    buf[0] = prev.first_byte if prev is not None else 0xD6
    buf[1:8] = b"eserved"
    canais = max(prev.counters[0] - 1, 0) if prev is not None else 2
    buf[COUNTER_OFFSET : COUNTER_OFFSET + 4] = (canais + 1).to_bytes(4, "little", signed=True)
    for grupo in grupos:
        if not 1 <= grupo < SN_SLOTS:
            raise ValueError(f"grupo fora do sn.bin: {grupo}")
        nome = prev.names[grupo] if prev is not None and prev.names[grupo] else "WYD"
        dados = nome.encode("utf-8")
        if len(dados) > NAME_LEN - 1:
            raise ValueError(f"nome longo no grupo {grupo}")
        buf[grupo * NAME_LEN : grupo * NAME_LEN + len(dados)] = dados
        inicio = COUNTER_OFFSET + grupo * 4
        buf[inicio : inicio + 4] = (grupo + 1).to_bytes(4, "little", signed=True)
    return bytes(buf)


def conferir_sn(conteudo: bytes, esperado: bytes) -> tuple[str, ...]:
    """Compara `sn.bin` byte a byte com o esperado."""
    if conteudo == esperado:
        return ()
    try:
        lido = decodificar_sn(conteudo)
    except ValueError as exc:
        return (str(exc),)
    alvo = decodificar_sn(esperado)
    erros: list[str] = []
    if lido.first_byte != alvo.first_byte:
        erros.append(f"sn.bin primeiro byte {lido.first_byte} != {alvo.first_byte}")
    if lido.names != alvo.names:
        erros.append(f"sn.bin nomes {lido.names!r} != {alvo.names!r}")
    if lido.counters != alvo.counters:
        erros.append(f"sn.bin contadores {lido.counters!r} != {alvo.counters!r}")
    return tuple(erros) or ("sn.bin: bytes diferem do esperado",)
