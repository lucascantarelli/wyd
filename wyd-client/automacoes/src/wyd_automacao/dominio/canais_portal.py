"""Validação pura do JSON de canais do portal para o launcher 7662."""

from __future__ import annotations

from dataclasses import dataclass
from typing import cast

GROUP_COUNT = 10
CHANNEL_COUNT = 11


@dataclass(frozen=True, slots=True)
class EsperadoCanais:
    """Celulas e grupos que o portal manda o launcher gravar."""

    list_version: str
    celulas: tuple[tuple[int, int, str], ...]
    grupos: tuple[int, ...]
    total_canais: int

    def mapa(self) -> dict[tuple[int, int], str]:
        """Mapa `(grupo, canal) -> endereco` esperado."""
        return {(grupo, canal): texto for grupo, canal, texto in self.celulas}


def _texto_valido(valor: str) -> bool:
    dados = valor.encode("utf-8")
    return 0 < len(dados) < 64 and all(0x21 <= byte <= 0x7E for byte in dados)


def _host_valido(valor: str) -> bool:
    return _texto_valido(valor) and ":" not in valor and "/" not in valor


def _url_status_valida(valor: str) -> bool:
    return _texto_valido(valor) and (valor.startswith("http://") or valor.startswith("https://"))


def _ler_ipv4(texto: str) -> tuple[int, int, int, int] | None:
    partes = texto.split(".")
    if len(partes) != 4:
        return None
    try:
        numeros = tuple(int(parte) for parte in partes)
    except ValueError:
        return None
    if any(numero < 0 or numero > 255 for numero in numeros):
        return None
    return cast(tuple[int, int, int, int], numeros)


def _origem_remota(url: str) -> tuple[int, int, int, int] | None:
    if url.startswith("http://"):
        resto = url[len("http://") :]
    elif url.startswith("https://"):
        resto = url[len("https://") :]
    else:
        return None
    autoridade = resto.split("/", 1)[0]
    host = autoridade.split(":", 1)[0]
    ip = _ler_ipv4(host)
    if ip is None or ip[0] == 127:
        return None
    return ip


def _mapear_loopback(host: str, base: tuple[int, int, int, int] | None) -> str | None:
    if base is None:
        return None
    ip = _ler_ipv4(host)
    if ip is None or ip[0] != 127 or ip[1] != 0 or ip[2] != 0 or ip[3] == 0:
        return None
    valor = int.from_bytes(bytes(base), "big") + (ip[3] - 1)
    if valor > 0xFFFFFFFF:
        return None
    return ".".join(str((valor >> turno) & 0xFF) for turno in (24, 16, 8, 0))


def _mapear_host(host: str, base: tuple[int, int, int, int] | None) -> str:
    return _mapear_loopback(host, base) or host


def _mapear_url(url: str, base: tuple[int, int, int, int] | None) -> str:
    if "://" not in url:
        return url
    esquema, resto = url.split("://", 1)
    if "/" in resto:
        autoridade, caminho = resto.split("/", 1)
        caminho = "/" + caminho
    else:
        autoridade, caminho = resto, ""
    if ":" in autoridade:
        host, porta = autoridade.rsplit(":", 1)
        sufixo = ":" + porta
    else:
        host, sufixo = autoridade, ""
    novo = _mapear_loopback(host, base)
    return f"{esquema}://{novo}{sufixo}{caminho}" if novo else url


def _inteiro(row: dict[str, object], campo: str, indice: int) -> int:
    valor = row.get(campo)
    if isinstance(valor, bool) or not isinstance(valor, int):
        raise ValueError(f"canal {indice}: {campo} invalido")
    return valor


def _texto(row: dict[str, object], campo: str, padrao: str = "") -> str:
    valor = row.get(campo, padrao)
    if valor is None:
        return padrao
    if not isinstance(valor, str):
        raise ValueError(f"campo {campo} invalido")
    return valor


def _booleano(row: dict[str, object], campo: str) -> bool:
    valor = row.get(campo, False)
    if valor is None:
        return False
    if not isinstance(valor, bool):
        raise ValueError(f"campo {campo} invalido")
    return valor


def montar_esperado(dados: dict[str, object], url: str) -> EsperadoCanais:
    """Valida o JSON do portal e monta as celulas esperadas no formato do launcher."""
    list_version = dados.get("list_version", "")
    if not isinstance(list_version, str):
        raise ValueError("list_version invalido")
    canais = dados.get("channels", [])
    if not isinstance(canais, list):
        raise ValueError("channels invalido")
    origem = _origem_remota(url)
    vistos: set[tuple[int, int]] = set()
    status: dict[int, str] = {}
    por_grupo: dict[int, dict[int, str]] = {}
    for indice, bruto in enumerate(canais):
        if not isinstance(bruto, dict):
            raise ValueError(f"canal {indice}: objeto esperado")
        row = cast(dict[str, object], bruto)
        grupo = _inteiro(row, "group_id", indice)
        canal = _inteiro(row, "channel", indice)
        if not 0 <= grupo < GROUP_COUNT or not 0 <= canal < CHANNEL_COUNT:
            raise ValueError(f"grupo {grupo} canal {canal} fora da grade")
        chave = (grupo, canal)
        if chave in vistos:
            raise ValueError(f"canal duplicado: grupo {grupo} canal {canal}")
        vistos.add(chave)
        if grupo == 0:
            continue
        ativo = _booleano(row, "enabled") and not _booleano(row, "maintenance")
        if canal == 0:
            url_status = _texto(row, "status_url")
            if ativo:
                if not _url_status_valida(url_status):
                    raise ValueError(f"status_url invalida no grupo {grupo}")
                status[grupo] = _mapear_url(url_status, origem)
            continue
        host = _texto(row, "host")
        if not _host_valido(host):
            raise ValueError(f"host invalido no grupo {grupo} canal {canal}")
        if ativo:
            por_grupo.setdefault(grupo, {})[canal] = _mapear_host(host, origem)
    celulas: list[tuple[int, int, str]] = []
    grupos: list[int] = []
    total = 0
    for grupo in sorted(por_grupo):
        canais_grupo = por_grupo[grupo]
        if not canais_grupo:
            continue
        grupos.append(grupo)
        if grupo in status:
            celulas.append((grupo, 0, status[grupo]))
        for canal in sorted(canais_grupo):
            celulas.append((grupo, canal, canais_grupo[canal]))
        total += len(canais_grupo)
    return EsperadoCanais(list_version, tuple(celulas), tuple(grupos), total)
