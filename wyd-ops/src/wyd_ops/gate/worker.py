"""Executa **um** domínio em processo próprio e imprime o resultado em JSON.

O gate é CPU-bound: threads disputam a GIL e deixam cada domínio mais lento. Um processo por
domínio sobrepõe o trabalho de verdade, isola caches e evita que uma falha de leitura derrube os
demais. O pai lê o JSON; o código de saída repete o veredito para quem chamar à mão.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

from .model import CheckResult
from .registry import DOMINIOS
from .workspace import Workspace


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(prog="wyd_ops.gate.worker", description=__doc__)
    parser.add_argument("dominio", choices=sorted(DOMINIOS))
    parser.add_argument("--root", type=Path, required=True, help="raiz do repositório")
    parser.add_argument("--site", type=Path, default=None, help="site gerado (domínio links)")
    args = parser.parse_args(argv)
    try:
        resultado = DOMINIOS[args.dominio].regra()(Workspace(args.root), args.site)
    except (SystemExit, Exception) as erro:  # o gate nunca esconde uma falha de leitura
        resultado = CheckResult(args.dominio, False, f"erro ao executar: {erro}")
    print(
        json.dumps(
            {
                "domain": resultado.domain,
                "ok": resultado.ok,
                "summary": resultado.summary,
                "problems": resultado.problems,
                "details": resultado.details,
            },
            ensure_ascii=False,
        )
    )
    return 0 if resultado.ok else 1


if __name__ == "__main__":
    sys.exit(main())
