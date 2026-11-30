"""Onde mora a documentação publicável.

A documentação de cada sistema vive na árvore real do site: `wyd-docs/docs/sistemas/<sistema>/`.
O `planejamento-1.0.0/` guarda o que não é publicado (dashboard, `lacunas.md`, migrations, `src/`,
`tests/`). Os checks leem as duas árvores quando procuram citações: a página mudou de lugar, a
citação continua sendo conferida.
"""

from __future__ import annotations

from collections.abc import Iterator
from pathlib import Path

from .workspace import Workspace

SITE = "wyd-docs/docs"
DOCS = f"{SITE}/sistemas"
PLANEJAMENTO = "planejamento-1.0.0"
RASTREABILIDADE = f"{PLANEJAMENTO}/wyd-db/docs/specs/rastreabilidade.md"


def paginas_publicadas(ws: Workspace) -> Iterator[Path]:
    """Todo `.md` publicado: a árvore do site e o planejamento que ainda cita números."""
    for base in (ws.root / SITE, ws.root / PLANEJAMENTO):
        if base.is_dir():
            yield from ws.files(base, "*.md")


def sistema(sistema_: str) -> str:
    """Caminho relativo das docs de um sistema."""
    return f"{DOCS}/{sistema_}"


def docs_do_sistema(raiz: Path, sistema_: str) -> list[Path]:
    """As duas árvores da documentação de um sistema: site publicado e planejamento."""
    bases = [raiz / DOCS / sistema_, raiz / PLANEJAMENTO / sistema_ / "docs"]
    return [base for base in bases if base.is_dir()]


def eh_publicada(raiz: Path, pagina: Path) -> bool:
    """A página está na árvore que o build publica?"""
    return pagina.is_relative_to(raiz / DOCS)
