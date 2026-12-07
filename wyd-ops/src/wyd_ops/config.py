"""Configuração resolvida uma vez por execução.

O CLI recebe uma raiz e deriva dela os caminhos que todo domínio usa. Nada de caminho
relativo espalhado pelos verificadores: quem precisa de `wyd-docs/docs` pede a
`Settings`, e o teste aponta a raiz para uma árvore temporária.
"""

from __future__ import annotations

from pathlib import Path

from pydantic import BaseModel, ConfigDict, field_validator, model_validator

PLANEJAMENTO = "planejamento-0.1.0"
SITE = "wyd-docs"


def descobrir_raiz(inicio: Path | None = None) -> Path:
    """Sobe a partir de `inicio` até a raiz que tem `planejamento-0.1.0/` e `wyd-docs/`."""
    atual = (inicio or Path.cwd()).resolve()
    for candidato in (atual, *atual.parents):
        if (candidato / PLANEJAMENTO).is_dir() and (candidato / SITE).is_dir():
            return candidato
    return atual


class Settings(BaseModel):
    """Caminhos do repositório, derivados da raiz e imutáveis durante a execução."""

    model_config = ConfigDict(frozen=True)

    root: Path

    @field_validator("root")
    @classmethod
    def _absoluta(cls, valor: Path) -> Path:
        return valor.expanduser().resolve()

    @model_validator(mode="after")
    def _arvore(self) -> Settings:
        if not self.root.is_dir():
            raise ValueError(f"raiz inexistente: {self.root}")
        return self

    @classmethod
    def de(cls, root: Path | str | None = None) -> Settings:
        return cls(root=Path(root) if root is not None else descobrir_raiz())

    @property
    def planning(self) -> Path:
        return self.root / PLANEJAMENTO

    @property
    def docs(self) -> Path:
        return self.root / SITE

    @property
    def content(self) -> Path:
        """Páginas publicadas: a fonte do site, escrita à mão no projeto `wyd-docs`."""
        return self.docs / "docs"

    @property
    def build(self) -> Path:
        """Área de trabalho do Zensical: `zensical.toml`, fonte copiada e saída do build."""
        return self.docs / ".build"

    @property
    def staging(self) -> Path:
        """Cópia da fonte publicada que o Zensical consome (páginas e stubs de redirect)."""
        return self.build / "docs"

    @property
    def config(self) -> Path:
        """`zensical.toml`: fonte única de configuração do site."""
        return self.docs / "zensical.toml"

    @property
    def site(self) -> Path:
        return self.docs / "site"

    @property
    def redirects(self) -> Path:
        return self.docs / "redirects.tsv"

    @property
    def tests(self) -> Path:
        return self.root / "wyd-ops" / "tests"
