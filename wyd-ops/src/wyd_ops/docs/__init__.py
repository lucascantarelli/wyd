"""Montagem do site MkDocs 2.0.

`build.montar` monta a área de trabalho (páginas, tema, navegação e stubs de redirect) e chama o
MkDocs. A fonte nunca é editada pelo build.
"""

from .build import BuildResult, montar, montar_async

__all__ = ["BuildResult", "montar", "montar_async"]
