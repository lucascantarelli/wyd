"""Hashes originais do cliente 7662 e conferencia dos tres arquivos."""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from types import MappingProxyType

HASHES_ORIGINAIS: Mapping[str, str] = MappingProxyType(
    {
        "WYD.exe": "04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8",
        "serverlist.bin": "d835aef985d7256683f5370a526bf783c72a611cccb62eba714e483370e8cec0",
        "sn.bin": "6ab77fae68f77b29d53f1375c6eaeabe85728b21b8a8f0013d0bf99513cd047a",
    }
)
NOMES_ORIGINAIS: tuple[str, ...] = ("WYD.exe", "serverlist.bin", "sn.bin")


@dataclass(frozen=True, slots=True)
class EstadoOriginais:
    """Resultado de `Get-WydEstadoCliente`: os tres hashes e o hash do cliente."""

    ok: bool
    wyd_original: bool
    serverlist_original: bool
    sn_original: bool
    cliente_hash: str = ""


def estado_originais(
    hashes: Mapping[str, str],
    esperados: Mapping[str, str] = HASHES_ORIGINAIS,
) -> EstadoOriginais:
    """Compara os hashes medidos com os originais esperados do cliente."""
    wyd = hashes.get("WYD.exe", "") == esperados["WYD.exe"]
    serverlist = hashes.get("serverlist.bin", "") == esperados["serverlist.bin"]
    sn = hashes.get("sn.bin", "") == esperados["sn.bin"]
    return EstadoOriginais(
        ok=wyd and serverlist and sn,
        wyd_original=wyd,
        serverlist_original=serverlist,
        sn_original=sn,
        cliente_hash=hashes.get("WYD.exe", ""),
    )
