"""Metadados de pull request: rótulo de área, rótulo de tamanho e marco herdado.

Fase 1 da migração dos scripts para o CLI. As regras que decidem vivem aqui, puras e testáveis sem
rede; `GitHub` é a única camada que fala com a API, e só é chamada quando não é `--dry-run`.

- **área** — o prefixo de caminho define `area/*`, e um PR que toca duas áreas recebe as duas;
- **tamanho** — a soma de adições e remoções do diff cai em uma faixa `size/*`;
- **marco** — o PR herda o milestone da issue que ele fecha (`Closes #N`), nunca sobrescreve o que já
  está definido à mão e não inventa marco quando a issue não tem nenhum.
"""

from __future__ import annotations

import itertools
import re
from collections.abc import Iterable, Sequence
from dataclasses import dataclass
from typing import Any

from ..github import GitHub, GitHubErro

AGENTE = "pr metadata"
#: A API devolve no máximo 100 arquivos por página.
POR_PAGINA = 100


@dataclass(frozen=True)
class Area:
    """Rótulo de área, com os prefixos de caminho que o aplicam."""

    nome: str
    cor: str
    descricao: str
    prefixos: tuple[str, ...]


@dataclass(frozen=True)
class Tamanho:
    """Faixa de tamanho do diff e o teto de linhas que a define."""

    nome: str
    limite: float
    cor: str
    descricao: str


#: Cor única das áreas. Cor e descrição só valem para rótulo **recém-criado**: `_garantir_label` cria
#: com `POST` e o `422` de "já existe" não atualiza a label existente. Por isso o catálogo espelha o que
#: está no GitHub — `#1d76db` e `Sistema wyd-<sistema>`, derivados do nome; `area/docs` e `area/ci`
#: mantêm o nome curto e descrevem o prefixo (exceção em `github-mapping.md` §2.1).
COR = "1d76db"


def _area(nome: str, *prefixos: str, descricao: str | None = None) -> Area:
    """Área do catálogo: a descrição é `Sistema <sistema>` do nome, salvo a exceção que a declara."""
    return Area(nome, COR, descricao or f"Sistema {nome.removeprefix('area/')}", prefixos)


AREAS: tuple[Area, ...] = (
    _area("area/wyd-db", "crates/wyd-db/", "planejamento-0.1.0/wyd-db/"),
    _area(
        "area/docs",
        "wyd-docs/",
        "planejamento-0.1.0/",
        descricao="site MkDocs e a raiz de planejamento-0.1.0/",
    ),
    _area("area/wyd-ops", "wyd-ops/", "docker-compose"),
    # `.cargo/` saiu do catálogo em 2026-12-11: a pasta não existe na árvore e o domínio `rotulos`
    # reprova prefixo que não casa com nada.
    _area("area/ci", ".github/", descricao="workflows, actions e scripts de CI"),
    _area("area/wyd-portal", "wyd-portal/"),
    # A janela Tauri (`crates/wyd-launcher-ui/`) é do mesmo sistema: o rótulo é um só.
    _area(
        "area/wyd-launcher",
        "crates/wyd-launcher/",
        "crates/wyd-launcher-ui/",
        "planejamento-0.1.0/wyd-launcher/",
    ),
    _area("area/wyd-client", "wyd-client/", "planejamento-0.1.0/wyd-client/"),
    _area("area/wyd-core", "crates/wyd-core/", "planejamento-0.1.0/wyd-core/"),
    _area("area/wyd-net", "crates/wyd-net/", "planejamento-0.1.0/wyd-net/"),
    _area("area/wyd-protocol", "crates/wyd-protocol/", "planejamento-0.1.0/wyd-protocol/"),
    _area("area/wyd-server", "crates/wyd-server/", "planejamento-0.1.0/wyd-server/"),
    _area("area/wyd-sim", "crates/wyd-sim/", "planejamento-0.1.0/wyd-sim/"),
    _area("area/wyd-bots", "crates/wyd-bots/", "planejamento-0.1.0/wyd-bots/"),
    _area("area/wyd-admin", "crates/wyd-admin/", "planejamento-0.1.0/wyd-admin/"),
)

TAMANHOS: tuple[Tamanho, ...] = (
    Tamanho("size/XS", 20, "3cbf00", "até 20 linhas"),
    Tamanho("size/S", 100, "5d9801", "21 a 100 linhas"),
    Tamanho("size/M", 400, "7f7203", "101 a 400 linhas"),
    Tamanho("size/L", 1000, "a14c09", "401 a 1000 linhas"),
    Tamanho("size/XL", float("inf"), "b60205", "mais de 1000 linhas"),
)

FECHAMENTO = re.compile(r"(?:closes|fixes|resolve[sd]?)\s+#(\d+)", re.IGNORECASE)


def areas_de(caminhos: Sequence[str]) -> list[Area]:
    """Áreas tocadas pelos caminhos do diff, na ordem do catálogo."""
    return [area for area in AREAS if any(caminho.startswith(area.prefixos) for caminho in caminhos)]


def tamanho_de(linhas: int) -> Tamanho:
    """Faixa de tamanho para o total de linhas alteradas."""
    return next(tamanho for tamanho in TAMANHOS if linhas <= tamanho.limite)


def issue_fechada(corpo: str | None) -> int | None:
    """Número da issue que o corpo declara fechar (`Closes`, `Fixes`, `Resolve`/`Resolves`)."""
    achado = FECHAMENTO.search(corpo or "")
    return int(achado.group(1)) if achado else None


@dataclass(frozen=True)
class Plano:
    """O que fazer com o PR: rótulos ausentes e marco a herdar."""

    arquivos: int
    linhas: int
    areas: tuple[Area, ...]
    tamanho: Tamanho
    novos: tuple[Area | Tamanho, ...]
    marco: int | None

    def resumo(self, numero: int) -> str:
        """Linha única, com o mesmo formato que o script antigo imprimia."""
        alvo = ", ".join(rotulo.nome for rotulo in self.novos) or "labels já presentes"
        linha = f"{AGENTE}: #{numero} {self.arquivos} arquivo(s), {self.linhas} linha(s) → {alvo}"
        return f"{linha}, milestone {self.marco}" if self.marco else linha


def planejar(
    caminhos: Sequence[str],
    linhas: int,
    labels_atuais: Iterable[str],
    marco_atual: int | None,
    marco_da_issue: int | None,
) -> Plano:
    """Decide os rótulos a adicionar e o marco a herdar, sem escrever nada.

    `marco_da_issue` chega já resolvido — quem chama só o busca quando o PR declara fechar uma issue.
    Marco definido à mão manda, e issue sem marco não inventa um.
    """
    areas = areas_de(caminhos)
    tamanho = tamanho_de(linhas)
    atuais = set(labels_atuais)
    novos = tuple(r for r in (*areas, tamanho) if r.nome not in atuais)
    marco = None if marco_atual is not None else marco_da_issue
    return Plano(len(caminhos), linhas, tuple(areas), tamanho, novos, marco)


def _garantir_label(github: GitHub, repo: str, rotulo: Area | Tamanho) -> None:
    """Cria o rótulo se faltar; `422` é o código de "já existe", e ele não atualiza cor nem descrição."""
    try:
        github.post(
            f"/repos/{repo}/labels",
            {"name": rotulo.nome, "color": rotulo.cor, "description": rotulo.descricao},
        )
    except GitHubErro as erro:
        if erro.status != 422:
            raise


def _arquivos(github: GitHub, repo: str, numero: int) -> list[dict[str, Any]]:
    """Todos os arquivos do diff, página a página."""
    arquivos: list[dict[str, Any]] = []
    for pagina in itertools.count(1):
        lote = github.get(f"/repos/{repo}/pulls/{numero}/files?per_page={POR_PAGINA}&page={pagina}")
        arquivos += lote
        if len(lote) < POR_PAGINA:
            return arquivos


def executar(
    repo: str,
    numero: int,
    token: str,
    dry_run: bool = False,
    cliente: GitHub | None = None,
) -> Plano:
    """Lê o PR, decide e — fora do `--dry-run` — garante rótulos e marco."""
    github = cliente or GitHub(token)
    pr = github.get(f"/repos/{repo}/pulls/{numero}")
    arquivos = _arquivos(github, repo, numero)
    marco_atual = (pr.get("milestone") or {}).get("number")
    marco_da_issue = None
    if marco_atual is None and (fechada := issue_fechada(pr.get("body"))) is not None:
        issue = github.get(f"/repos/{repo}/issues/{fechada}")
        marco_da_issue = (issue.get("milestone") or {}).get("number")
    plano = planejar(
        [arquivo["filename"] for arquivo in arquivos],
        sum(arquivo["additions"] + arquivo["deletions"] for arquivo in arquivos),
        [rotulo["name"] for rotulo in pr.get("labels") or []],
        marco_atual,
        marco_da_issue,
    )
    if dry_run:
        return plano
    for rotulo in plano.novos:
        _garantir_label(github, repo, rotulo)
    if plano.novos:
        github.post(
            f"/repos/{repo}/issues/{numero}/labels",
            {"labels": [rotulo.nome for rotulo in plano.novos]},
        )
    if plano.marco is not None:
        github.patch(f"/repos/{repo}/issues/{numero}", {"milestone": plano.marco})
    return plano
