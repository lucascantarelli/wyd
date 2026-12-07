"""Montagem do site Zensical.

`build.montar` prepara a área de trabalho (cópia da fonte, `zensical.toml` e stubs de redirect) e
chama o Zensical. A fonte nunca é editada pelo build.
"""

from .build import BuildResult, montar

__all__ = ["BuildResult", "montar"]
