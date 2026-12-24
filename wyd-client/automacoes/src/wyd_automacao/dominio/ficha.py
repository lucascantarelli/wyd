"""Parser puro da `ficha.md` gerada pela CLI `wyd-captura`."""

from __future__ import annotations

import re
from dataclasses import dataclass

from wyd_automacao.dominio.validacao import validar_sha256

_LINHA_TABELA = re.compile(r"^\|\s*(.+?)\s*\|\s*(.*?)\s*\|")


def _inteiro(valor: str) -> int:
    try:
        numero = int(valor)
    except ValueError as exc:
        raise ValueError(f"valor inteiro invalido na ficha: {valor!r}") from exc
    if numero < 0:
        raise ValueError("valor da ficha nao pode ser negativo")
    return numero


def _booleano(valor: str) -> bool:
    return valor.strip().lower() == "true"


def _extra(extras: dict[str, str], *chaves: str) -> str:
    for chave in chaves:
        if chave in extras:
            return extras[chave]
    return ""


@dataclass(frozen=True, slots=True)
class FichaCaptura:
    """Campos da ficha; os defaults reproduzem `Get-WydFicha` do PowerShell."""

    sessao: str = ""
    inicio_utc: str = ""
    cenario: str = ""
    operador: str = ""
    peer: str = ""
    escuta: str = ""
    cliente: str = ""
    sha_cliente_antes: str = ""
    sha_cliente_depois: str = ""
    tamanho_cliente_depois: int = 0
    client_changed: bool = True
    restauracao: str = ""
    bruto: str = ""
    sha_bruto: str = ""
    completa: bool = False
    motivo: str = ""
    registros: int = 0
    bytes_c2s: int = 0
    bytes_s2c: int = 0
    marcas: tuple[str, ...] = ()

    @property
    def sha_bruto_valido(self) -> bool:
        """Informa se a ficha traz um SHA-256 de bruto em formato valido."""
        try:
            validar_sha256(self.sha_bruto, permitir_vazio=True)
        except ValueError:
            return False
        return bool(self.sha_bruto)


def ler_ficha(texto: str) -> FichaCaptura:
    """Extrai a ficha com a mesma precedencia de chaves de `Get-WydFicha`.

    Linhas das secoes extras do formato real (marcas e segunda leitura) ficam
    fora dos campos da tabela principal.
    """
    completa = False
    motivo = ""
    client_changed = True
    registros = 0
    bytes_c2s = 0
    bytes_s2c = 0
    sha_bruto = ""
    bytes_vistos = 0
    extras: dict[str, str] = {}

    for linha in texto.splitlines():
        achado = _LINHA_TABELA.match(linha)
        if not achado:
            continue
        chave = achado.group(1).strip()
        valor = achado.group(2).strip()
        chave_min = chave.lower()
        if "completa" in chave_min:
            completa = _booleano(valor)
        elif "motivo" in chave_min:
            motivo = valor
        elif "client_changed" in chave_min:
            client_changed = _booleano(valor)
        elif "registros" in chave_min:
            registros = _inteiro(valor)
        elif "bytes" in chave_min:
            numero = _inteiro(valor)
            if bytes_vistos == 0:
                bytes_c2s = numero
            else:
                bytes_s2c = numero
            bytes_vistos += 1
        elif "sha-256 do bruto" in chave_min:
            sha_bruto = valor
        else:
            extras[chave] = valor

    marcas_texto = extras.get("Marcas", "")
    marcas: tuple[str, ...] = ()
    if marcas_texto and marcas_texto != "(nenhuma)":
        marcas = tuple(parte.strip() for parte in marcas_texto.split(",") if parte.strip())

    tamanho_texto = extras.get("Tamanho do cliente (depois)", "")
    tamanho = _inteiro(tamanho_texto) if tamanho_texto else 0

    return FichaCaptura(
        sessao=_extra(extras, "Sessão", "Sessao"),
        inicio_utc=_extra(extras, "Início (UTC)", "Inicio (UTC)"),
        cenario=_extra(extras, "Cenário", "Cenario"),
        operador=_extra(extras, "Operador"),
        peer=_extra(extras, "Peer"),
        escuta=_extra(extras, "Escuta"),
        cliente=_extra(extras, "Cliente"),
        sha_cliente_antes=_extra(extras, "SHA-256 do cliente (antes)"),
        sha_cliente_depois=_extra(extras, "SHA-256 do cliente (depois)"),
        tamanho_cliente_depois=tamanho,
        client_changed=client_changed,
        restauracao=_extra(extras, "Restauração automática", "Restauracao automatica"),
        bruto=_extra(extras, "Bruto"),
        sha_bruto=sha_bruto,
        completa=completa,
        motivo=motivo,
        registros=registros,
        bytes_c2s=bytes_c2s,
        bytes_s2c=bytes_s2c,
        marcas=marcas,
    )
