"""Console e log.

Duas saídas, de propósito: o resultado legível (tabela, JSON) vai para `stdout`; o log
operacional vai para `stderr`. Assim `--json` continua sendo um documento válido mesmo
com aviso no meio da execução.
"""

from __future__ import annotations

import logging

from rich.console import Console
from rich.logging import RichHandler
from rich.theme import Theme

TEMA = Theme(
    {
        "ok": "bold green",
        "falha": "bold red",
        "aviso": "bold yellow",
        "info": "cyan",
        "titulo": "bold white",
        "fraco": "dim",
    }
)

saida = Console(theme=TEMA, highlight=False, soft_wrap=False)
erros = Console(theme=TEMA, stderr=True, highlight=False, soft_wrap=False)

LOGGER = "wyd_ops"


def configurar_log(verboso: bool = False) -> logging.Logger:
    """Liga o log Rich uma vez por processo; chamadas repetidas não duplicam handler."""
    logger = logging.getLogger(LOGGER)
    logger.handlers.clear()
    logger.addHandler(
        RichHandler(
            console=erros,
            show_path=False,
            show_time=False,
            show_level=False,
            markup=True,
            rich_tracebacks=True,
        )
    )
    logger.setLevel(logging.DEBUG if verboso else logging.INFO)
    logger.propagate = False
    return logger


def log() -> logging.Logger:
    return logging.getLogger(LOGGER)
