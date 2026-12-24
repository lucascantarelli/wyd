"""Logs estruturados e redacao de segredos da automacao."""

from __future__ import annotations

import logging
from collections.abc import MutableMapping
from typing import Any

import structlog

CHAVES_SENSIVEIS = frozenset(
    {
        "autorizacao",
        "authorization",
        "cookie",
        "hash",
        "password",
        "pin",
        "segredo",
        "senha",
        "secret",
        "token",
    }
)
VALOR_REDIGIDO = "[REDACTED]"


def redigir(valor: Any) -> Any:
    """Remove valores sensiveis de mapas/listas antes de qualquer renderer."""
    if isinstance(valor, dict):
        return {
            chave: (VALOR_REDIGIDO if str(chave).lower() in CHAVES_SENSIVEIS else redigir(item))
            for chave, item in valor.items()
        }
    if isinstance(valor, (list, tuple)):
        return [redigir(item) for item in valor]
    return valor


def processador_redacao(
    logger: Any,
    method_name: str,
    event_dict: MutableMapping[str, Any],
) -> dict[str, Any]:
    """Processador structlog que aplica a redacao ao evento."""
    _ = (logger, method_name)
    return dict(redigir(dict(event_dict)))


def configurar_logs(*, json_saida: bool = True) -> None:
    """Configura structlog para JSONL (arquivo/--json) ou console humano."""
    renderer: Any = (
        structlog.processors.JSONRenderer(sort_keys=True)
        if json_saida
        else structlog.dev.ConsoleRenderer()
    )
    structlog.configure(
        processors=[
            structlog.processors.add_log_level,
            structlog.processors.TimeStamper(fmt="iso", utc=True),
            processador_redacao,
            renderer,
        ],
        wrapper_class=structlog.make_filtering_bound_logger(logging.INFO),
        logger_factory=structlog.PrintLoggerFactory(),
        cache_logger_on_first_use=False,
    )
