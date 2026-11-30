"""Gate único de documentação.

O pacote reexporta o índice compartilhado e o contrato de resultado. As regras vivem em
`checks/` e o registro de domínios em `registry.py`.
"""

from .model import CheckResult
from .workspace import Workspace

__all__ = ["CheckResult", "Workspace"]
