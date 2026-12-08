"""Registro dos domínios: nome, título e o módulo que sabe executar a regra.

Um domínio novo entra aqui e em `ORDEM`; o CLI, o `--json` e os testes passam a
enxergá-lo sem nenhuma alteração. O registro é a única tabela de domínios do pacote.

A regra mora em `.checks.<nome>` e é importada **sob demanda**. O worker roda um domínio só,
então importar todos na partida gastava ~0,65 s por processo sem nenhum proveito.
"""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass
from importlib import import_module
from pathlib import Path

from .model import CheckResult
from .workspace import Workspace

Regra = Callable[[Workspace, "Path | None"], CheckResult]


@dataclass(frozen=True)
class Domain:
    nome: str
    titulo: str
    precisa_site: bool = False

    def regra(self) -> Regra:
        """Importa só o módulo deste domínio e devolve a regra na assinatura do runner."""
        modulo = import_module(f".checks.{self.nome}", __package__)
        if self.precisa_site:
            return modulo.run
        return lambda ws, site: modulo.run(ws)


DOMINIOS: dict[str, Domain] = {
    "layout": Domain("layout", "Layout da árvore"),
    "ambiente": Domain("ambiente", "Variáveis de ambiente"),
    "alvos": Domain("alvos", "Alvos do wyd-db"),
    "antiskip": Domain("antiskip", "Anti-skip do aceite"),
    "skills": Domain("skills", "Skills e integrações"),
    "provas": Domain("provas", "Provas por item das skills"),
    "caminhos": Domain("caminhos", "Caminhos citados"),
    "lacunas": Domain("lacunas", "Lacunas e evidência"),
    "links": Domain("links", "Links do site", precisa_site=True),
    "contagens": Domain("contagens", "Contagens citadas"),
    "testes": Domain("testes", "Contagem de testes citada"),
    "issues": Domain("issues", "Páginas de issue"),
    "censos": Domain("censos", "Censos de estado"),
    "capacidades": Domain("capacidades", "Capacidades medidas"),
    "hoje": Domain("hoje", "Afirmações de estado"),
    "frescor": Domain("frescor", "Frescor das premissas"),
    "workflows": Domain("workflows", "Workflows e actions"),
    "pinos": Domain("pinos", "Política de pin"),
    "rotulos": Domain("rotulos", "Rótulos de área"),
}

ORDEM: tuple[str, ...] = (
    "layout",
    "ambiente",
    "alvos",
    "antiskip",
    "skills",
    "provas",
    "caminhos",
    "lacunas",
    "links",
    "contagens",
    "testes",
    "issues",
    "censos",
    "capacidades",
    "hoje",
    "frescor",
    "workflows",
    "pinos",
    "rotulos",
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
