"""Registro dos domínios: nome, título e a função que executa a regra.

Um domínio novo entra aqui e em `ORDEM`; o CLI, o `--json` e os testes passam a
enxergá-lo sem nenhuma alteração. O registro é a única tabela de domínios do pacote.
"""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

from .checks import (
    alvos,
    caminhos,
    capacidades,
    censos,
    contagens,
    hoje,
    issues,
    lacunas,
    layout,
    links,
    pinos,
    skills,
    workflows,
)
from .model import CheckResult
from .workspace import Workspace

Regra = Callable[[Workspace, "Path | None"], CheckResult]


@dataclass(frozen=True)
class Domain:
    nome: str
    titulo: str
    regra: Regra
    precisa_site: bool = False


def _nativo(regra: Callable[[Workspace], CheckResult]) -> Regra:
    return lambda ws, site: regra(ws)


DOMINIOS: dict[str, Domain] = {
    "layout": Domain("layout", "Layout da árvore", _nativo(layout.run)),
    "alvos": Domain("alvos", "Alvos do wyd-db", _nativo(alvos.run)),
    "skills": Domain("skills", "Skills e integrações", _nativo(skills.run)),
    "caminhos": Domain("caminhos", "Caminhos citados", _nativo(caminhos.run)),
    "lacunas": Domain("lacunas", "Lacunas e evidência", _nativo(lacunas.run)),
    "links": Domain("links", "Links do site", links.run, precisa_site=True),
    "contagens": Domain("contagens", "Contagens citadas", _nativo(contagens.run)),
    "issues": Domain("issues", "Páginas de issue", _nativo(issues.run)),
    "censos": Domain("censos", "Censos de estado", _nativo(censos.run)),
    "capacidades": Domain("capacidades", "Capacidades medidas", _nativo(capacidades.run)),
    "hoje": Domain("hoje", "Afirmações de estado", _nativo(hoje.run)),
    "workflows": Domain("workflows", "Workflows e actions", _nativo(workflows.run)),
    "pinos": Domain("pinos", "Política de pin", _nativo(pinos.run)),
}

ORDEM: tuple[str, ...] = (
    "layout",
    "alvos",
    "skills",
    "caminhos",
    "lacunas",
    "links",
    "contagens",
    "issues",
    "censos",
    "capacidades",
    "hoje",
    "workflows",
    "pinos",
)

# O ciclo curto não depende de MkDocs: tudo menos os links do site gerado.
RAPIDO: tuple[str, ...] = tuple(nome for nome in ORDEM if nome != "links")


def selecionar(pedidos: list[str] | tuple[str, ...] | None) -> tuple[str, ...]:
    """Valida os nomes pedidos e devolve na ordem canônica, sem duplicata."""
    if not pedidos:
        return RAPIDO
    desconhecidos = [nome for nome in pedidos if nome not in DOMINIOS]
    if desconhecidos:
        validos = ", ".join(ORDEM)
        raise ValueError(f"domínio desconhecido: {', '.join(desconhecidos)}; válidos: {validos}")
    pedido = set(pedidos)
    return tuple(nome for nome in ORDEM if nome in pedido)
