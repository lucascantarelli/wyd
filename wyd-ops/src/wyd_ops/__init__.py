"""CLI de operação do WYD 0.1.0.

O pacote concentra duas responsabilidades que antes viviam em scripts separados:

- `gate`: a verificação única da documentação (layout, ambiente, alvos, antiskip, skills,
  provas, caminhos, lacunas, links, testes, issues, workflows, pinos e rotulos);
- `docs`: a montagem do site MkDocs 2.0 a partir das páginas publicadas em `wyd-docs/docs/`.

Cada regra continua em um módulo de `gate/checks/`; este pacote só orquestra, compartilha
o índice da árvore e formata a saída.
"""

from .config import Settings
from .gate.workspace import Workspace

__all__ = ["Settings", "Workspace", "__version__"]

__version__ = "1.0.0.dev0"
