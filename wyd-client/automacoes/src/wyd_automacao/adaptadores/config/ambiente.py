"""Caminhos padrao da automacao derivados do ambiente (sem ler `.env`)."""

from __future__ import annotations

import os
from pathlib import Path

PIDFILE_RELAY_PADRAO = Path("/tmp/relay-restart.pid")  # noqa: S108 - contrato legado


def _local_appdata() -> Path:
    local = os.environ.get("LOCALAPPDATA")
    if local:
        return Path(local)
    return Path.home() / "AppData" / "Local"


def automacoes_root() -> Path:
    return _local_appdata() / "WYD" / "automacoes"


def logs_root() -> Path:
    return automacoes_root() / "logs"


def originais_root() -> Path:
    return automacoes_root() / "originais"


def bin_dir_padrao() -> Path:
    override = os.environ.get("WYD_BIN_CAPTURA")
    if override:
        return Path(override)
    return _local_appdata() / "WYD" / "bin" / "captura-2026-12-20"


def client_dir_padrao() -> Path:
    override = os.environ.get("WYD_CLIENTE_DIR")
    if override:
        return Path(override)
    return Path("D:\\wyd-client\\client")


def capture_root_padrao() -> Path:
    override = os.environ.get("WYD_CAPTURE_ROOT")
    if override:
        return Path(override)
    return automacoes_root() / "sessoes"


def sessoes_incompletas_root(capture_root: Path) -> Path:
    """Raiz `sessoes-incompletas` como no legado (padrao ou `<capture_root>-incompletas`)."""
    padrao = automacoes_root() / "sessoes"
    if str(capture_root).rstrip("\\/").casefold() == str(padrao).rstrip("\\/").casefold():
        return automacoes_root() / "sessoes-incompletas"
    return Path(str(capture_root).rstrip("\\/") + "-incompletas")


def relay_pidfile_padrao() -> Path:
    override = os.environ.get("WYD_RELAY_PIDFILE")
    if override:
        return Path(override)
    if os.name == "nt":
        return logs_root() / "relay-restart.pid"
    return PIDFILE_RELAY_PADRAO


def evidencias_root() -> Path:
    override = os.environ.get("WYD_EVIDENCIAS_ROOT")
    if override:
        return Path(override)
    return automacoes_root() / "evidencias"
