"""Árvore temporária das fixtures do gate.

Um teste de domínio monta a árvore que a fixture descreve e aponta o `Workspace`
para ela; nada aqui toca o repositório.
"""

from __future__ import annotations

import tempfile
from pathlib import Path


def _repo(dados: dict[str, str]) -> Path:
    pasta = Path(tempfile.mkdtemp(prefix="gate-fixture-"))
    for relativo, conteudo in dados.items():
        destino = pasta / relativo
        destino.parent.mkdir(parents=True, exist_ok=True)
        destino.write_text(conteudo, encoding="utf-8")
    return pasta
