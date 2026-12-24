"""Validacoes puras compartilhadas pelo dominio da automacao."""

from __future__ import annotations

import re
from datetime import datetime

_SHA256 = re.compile(r"^[0-9a-f]{64}$")


def validar_utc(valor: str, campo: str = "timestamp") -> str:
    """Exige ISO-8601 em UTC com sufixo Z (segundos ou fracao)."""
    if not valor.endswith("Z"):
        raise ValueError(f"{campo} deve estar em UTC com sufixo Z")
    try:
        datetime.fromisoformat(valor)
    except ValueError as exc:
        raise ValueError(f"{campo} deve ser ISO-8601 UTC") from exc
    return valor


def sem_bom(texto: str) -> str:
    """Remove o BOM UTF-8 que o PowerShell 5.1 grava no inicio do arquivo."""
    return texto.removeprefix("\ufeff")


def validar_sha256(valor: str, *, permitir_vazio: bool = False) -> str:
    """Valida SHA-256 em 64 hex minusculos; opcionalmente aceita vazio."""
    if not valor and permitir_vazio:
        return valor
    if not _SHA256.fullmatch(valor):
        raise ValueError("sha256 deve ter 64 hex minusculos")
    return valor
