"""Deriva entre o catálogo de `AREAS` e as labels reais do GitHub, só leitura.

`pr metadata` cria a label que falta com `POST /labels`, e `_garantir_label` trata o `422` de "já existe"
como sucesso — o `422` não atualiza cor nem descrição. É por isso que o catálogo pode divergir do que o
repositório mostra, e o gate não enxerga: ele roda sem rede e sem token, no ciclo curto e no CI.

Este módulo é o olho que falta, e de propósito **fora** do gate: só faz `GET` em `/labels` e em
`/issues`, relata e sai. Compara as quatro dimensões que o catálogo publica e o repositório guarda:

- **cor** e **descrição** de cada área de `AREAS`, contra a label de mesmo nome;
- **presença** — área do catálogo sem label no GitHub;
- **uso** — itens que carregam a label: zero é área publicada que ninguém usa, e label `area/*` fora do
  catálogo é resíduo de renomeação (ou prefixo novo que não entrou em `AREAS`).

Falha de rede ou de token sobe como `GitHubErro`, nunca como relatório vazio.
"""

from __future__ import annotations

import itertools
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from typing import Any

from ..github import GitHub
from ..pr.metadata import AREAS, Area

#: Máximo que a API devolve por página em `/labels` e `/issues`.
POR_PAGINA = 100
#: Escopo do catálogo: só rótulo `area/*` é comparado; `size/*` e `fase/*` não são do `AREAS`.
ESCOPO = "area/"


@dataclass(frozen=True)
class Rotulo:
    """Como a label está no repositório: nome, cor, descrição e quantos itens a carregam."""

    nome: str
    cor: str
    descricao: str
    uso: int = 0


@dataclass(frozen=True)
class Divergencia:
    """Um ponto em que o repositório não diz o que o catálogo manda.

    `esperado` é o que `AREAS` publica (ausente quando a label não é do catálogo); `real` é o que o
    GitHub tem hoje (ausente quando a label não existe).
    """

    tipo: str
    esperado: Rotulo | None
    real: Rotulo | None

    @property
    def nome(self) -> str:
        rotulo = self.real or self.esperado
        assert rotulo is not None
        return rotulo.nome

    def linha(self) -> str:
        """Uma linha legível com nome, cor, descrição e uso — o que a divergência mostra."""
        esperado = self.esperado
        real = self.real
        if self.tipo == "ausente":
            assert esperado is not None
            return (
                f"{esperado.nome} [ausente] catálogo {esperado.cor} {esperado.descricao!r}; "
                "nenhuma label no GitHub"
            )
        assert real is not None
        if self.tipo == "extra":
            return (
                f"{real.nome} [extra] {real.cor} {real.descricao!r}; uso {real.uso}; "
                f"fora do catálogo `{ESCOPO}*`"
            )
        if self.tipo == "cor":
            assert esperado is not None
            return (
                f"{real.nome} [cor] {real.cor} no GitHub, {esperado.cor} no catálogo; "
                f"{real.descricao!r}; uso {real.uso}"
            )
        if self.tipo == "descrição":
            assert esperado is not None
            return (
                f"{real.nome} [descrição] {real.descricao!r} no GitHub, {esperado.descricao!r} no "
                f"catálogo; {real.cor}; uso {real.uso}"
            )
        return f"{real.nome} [sem-uso] {real.cor} {real.descricao!r}; nenhum item carrega a label"

    def como_dicionario(self) -> dict[str, Any]:
        """Forma JSON da divergência: o real, o esperado e o uso lado a lado.

        As chaves são as do resto do CLI (`ok`, `summary`, `items`…), em inglês e `snake_case`; só os
        valores herdados do domínio — o tipo e a descrição do repositório — ficam em português.
        """
        return {
            "type": self.tipo,
            "name": self.nome,
            "github": None
            if self.real is None
            else {"color": self.real.cor, "description": self.real.descricao, "usage": self.real.uso},
            "catalog": None
            if self.esperado is None
            else {"color": self.esperado.cor, "description": self.esperado.descricao},
        }


@dataclass(frozen=True)
class Relatorio:
    """O que a leitura encontrou: catálogo, repositório e as divergências entre os dois."""

    conferidas: int
    rotulos: int
    itens: int
    divergencias: tuple[Divergencia, ...]

    @property
    def ok(self) -> bool:
        return not self.divergencias

    def resumo(self) -> str:
        estado = "catálogo e repositório concordam" if self.ok else f"{len(self.divergencias)} divergência(s)"
        return (
            f"{self.conferidas} área(s) do catálogo × {self.rotulos} rótulo(s) e {self.itens} item(ns) "
            f"do GitHub: {estado}"
        )

    def como_dicionario(self) -> dict[str, Any]:
        """Mesma forma do resumo humano: `ok` e `summary` como em qualquer domínio do gate."""
        return {
            "ok": self.ok,
            "summary": self.resumo(),
            "areas": self.conferidas,
            "labels": self.rotulos,
            "items": self.itens,
            "divergences": [divergencia.como_dicionario() for divergencia in self.divergencias],
        }


def comparar(catalogo: Sequence[Area], reais: Mapping[str, Rotulo]) -> tuple[Divergencia, ...]:
    """Compara cor, descrição, presença e uso de cada área; devolve uma entrada por divergência.

    A ordem é a do catálogo e depois a alfabética dos extras, então dois relatórios da mesma árvore
    saem iguais.
    """
    divergencias: list[Divergencia] = []
    nomes = {area.nome for area in catalogo}
    for area in catalogo:
        esperado = Rotulo(area.nome, area.cor, area.descricao)
        real = reais.get(area.nome)
        if real is None:
            divergencias.append(Divergencia("ausente", esperado, None))
            continue
        if real.cor.lower() != area.cor.lower():
            divergencias.append(Divergencia("cor", esperado, real))
        if real.descricao != area.descricao:
            divergencias.append(Divergencia("descrição", esperado, real))
        if real.uso == 0:
            divergencias.append(Divergencia("sem-uso", esperado, real))
    for nome, real in sorted(reais.items()):
        if nome.startswith(ESCOPO) and nome not in nomes:
            divergencias.append(Divergencia("extra", None, real))
    return tuple(divergencias)


def _paginas(github: GitHub, caminho: str) -> list[Any]:
    """Todas as páginas de um endpoint de lista; `GET` do cliente já repete quando é transitório."""
    itens: list[Any] = []
    separador = "&" if "?" in caminho else "?"
    for pagina in itertools.count(1):
        lote = github.get(f"{caminho}{separador}per_page={POR_PAGINA}&page={pagina}")
        itens += lote
        if len(lote) < POR_PAGINA:
            return itens


def ler(github: GitHub, repo: str) -> tuple[dict[str, Rotulo], int]:
    """Lê labels e itens do repositório — só `GET` — e conta o uso de cada label.

    A contagem vem dos itens, não de `/labels`: a resposta de `/labels` não traz uso, e um campo que a
    API não publica não pode ser inventado. `state=all` inclui fechados, que também são histórico de uso.
    """
    usos: dict[str, int] = {}
    itens = _paginas(github, f"/repos/{repo}/issues?state=all")
    for item in itens:
        for rotulo in item.get("labels") or []:
            usos[rotulo["name"]] = usos.get(rotulo["name"], 0) + 1
    reais = {
        rotulo["name"]: Rotulo(
            rotulo["name"], rotulo["color"], rotulo.get("description") or "", usos.get(rotulo["name"], 0)
        )
        for rotulo in _paginas(github, f"/repos/{repo}/labels")
    }
    return reais, len(itens)


def executar(
    repo: str,
    token: str,
    cliente: GitHub | None = None,
    catalogo: Sequence[Area] = AREAS,
) -> Relatorio:
    """Lê o repositório e compara com o catálogo; não escreve em nenhum caminho da API."""
    github = cliente or GitHub(token)
    reais, itens = ler(github, repo)
    return Relatorio(len(catalogo), len(reais), itens, comparar(catalogo, reais))
