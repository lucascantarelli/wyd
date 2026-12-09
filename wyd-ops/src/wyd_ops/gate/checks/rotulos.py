"""Rótulos de área: pasta de topo ou crate real sem `area/*` que o pegue reprova.

`pr metadata` aplica `area/*` pelo prefixo de caminho do catálogo de `pr.metadata.AREAS`. Caminho novo
que nenhum prefixo cobre entraria em PR **sem rótulo de área** e ninguém notaria: o job `metadados`
só falha quando a API falha. Este domínio fecha o laço, sem rede:

1. **pasta sem rótulo** — cada diretório de topo precisa de um prefixo em `AREAS` que o cubra (ele
   mesmo com `/`, ou mais fundo nele). Pasta declarada em `SEM_AREA`, com motivo, sai da medida e é
   impressa como isenta — é como a configuração de agente/IDE fica fora sem virar buraco silencioso.
2. **crate sem rótulo** — `crates/` é contêiner de sistemas, então a medida desce um nível: cada
   `crates/<nome>/` precisa de prefixo que o cubra por inteiro. Um crate novo não se esconde atrás do
   prefixo do vizinho (`crates/wyd-db/` não cobre `crates/wyd-sim/`). Crate em `SEM_CRATE`, com
   motivo, é isento.
3. **prefixo morto** — prefixo que não casa com nada na árvore promete rótulo que nunca mais será
   aplicado e reprova. Prefixo sem `/` é tratado como começo de nome de arquivo (`docker-compose`).

Crate sem prefixo não é regra para o gate inventar: o problema nomeia o caminho, e a decisão — qual
`area/*` o crate recebe — é da equipe, no catálogo de `pr.metadata.AREAS`.

A árvore medida é a que existe sob `--root`, e `deprecated/` não faz parte dela: é legado local que o
`.dockerignore` também exclui do contexto da imagem, então host e container medem as mesmas pastas. Por
isso ele está em `IGNORAR`, junto do que não é árvore do projeto (`.git`, `target`), e não em
`SEM_AREA` — isenção é para pasta que a árvore tem e a regra dispensa. O resumo ainda conta só as
pastas de `SEM_AREA` presentes: anunciar isenção de pasta ausente seria inventar medida.
"""

from __future__ import annotations

from ...pr.metadata import AREAS, Area
from ..model import CheckResult
from ..workspace import Workspace

CRATES = "crates"

IGNORAR = {
    ".git",
    ".freebuff",
    # Metadados locais do cliente (anexos do workspace), como `.freebuff`: não é árvore do projeto.
    ".cloud-attachments",
    ".tmp",
    # Legado local: fora do contexto da imagem (`.dockerignore`) e fora da árvore do projeto.
    "deprecated",
    "target",
    "node_modules",
    "site",
    ".build",
    ".venv",
    ".pytest_cache",
    ".ruff_cache",
}
#: Pasta de topo sem `area/*` por decisão, com o motivo — nada sai da medida em silêncio.
SEM_AREA: dict[str, str] = {
    ".agents": "configuração de agente, prompt e skill; não é área de produto",
    ".vscode": "configuração de IDE compartilhada",
}
#: Crate sem `area/*` por decisão, com o motivo — vazio enquanto a equipe não decidir.
SEM_CRATE: dict[str, str] = {}


def _pastas(ws: Workspace) -> list[str]:
    return sorted(p.name for p in ws.root.iterdir() if p.is_dir() and p.name not in IGNORAR)


def _crates(ws: Workspace) -> list[str]:
    pasta = ws.root / CRATES
    if not pasta.is_dir():
        return []
    return sorted(p.name for p in pasta.iterdir() if p.is_dir() and p.name not in IGNORAR)


def _prefixos(areas: tuple[Area, ...]) -> list[str]:
    return [prefixo for area in areas for prefixo in area.prefixos]


def _coberta(pasta: str, prefixos: list[str]) -> bool:
    return any(prefixo == f"{pasta}/" or prefixo.startswith(f"{pasta}/") for prefixo in prefixos)


def _existe(ws: Workspace, prefixo: str) -> bool:
    if prefixo.endswith("/"):
        return (ws.root / prefixo.rstrip("/")).is_dir()
    return any(p.name.startswith(prefixo) for p in ws.root.iterdir())


def verificar(ws: Workspace, areas: tuple[Area, ...] = AREAS) -> list[str]:
    """Devolve os problemas de cobertura; vazio quando pasta e crate têm rótulo."""
    prefixos = _prefixos(areas)
    problemas: list[str] = []
    for pasta in _pastas(ws):
        if pasta in SEM_AREA:
            continue
        if not _coberta(pasta, prefixos):
            problemas.append(
                f"{pasta}/: nenhum prefixo de `AREAS` cobre esta pasta; um PR que a toca fica sem `area/*`"
            )
    for crate in _crates(ws):
        if crate in SEM_CRATE:
            continue
        caminho = f"{CRATES}/{crate}"
        if not _coberta(caminho, prefixos):
            problemas.append(
                f"{caminho}/: nenhum prefixo de `AREAS` cobre este crate; um PR que o toca fica sem `area/*`"
            )
    for prefixo in sorted(set(prefixos)):
        if not _existe(ws, prefixo):
            problemas.append(f"{prefixo}: prefixo de `AREAS` sem caminho na árvore")
    return problemas


def run(ws: Workspace, areas: tuple[Area, ...] = AREAS) -> CheckResult:
    problemas = verificar(ws, areas)
    prefixos = _prefixos(areas)
    pastas = _pastas(ws)
    crates = _crates(ws)
    cobertas = [pasta for pasta in pastas if pasta in SEM_AREA or _coberta(pasta, prefixos)]
    cobertos = [crate for crate in crates if crate in SEM_CRATE or _coberta(f"{CRATES}/{crate}", prefixos)]
    isentas = sum(1 for pasta in pastas if pasta in SEM_AREA)
    isentos = sum(1 for crate in crates if crate in SEM_CRATE)
    resumo = (
        f"{len(areas)} rótulo(s) de área, {len(prefixos)} prefixo(s); "
        f"{len(cobertas)} de {len(pastas)} pasta(s) de topo e {len(cobertos)} de {len(crates)} "
        f"crate(s) cobertos; {isentas} pasta(s) e {isentos} crate(s) isentos"
    )
    if problemas:
        return CheckResult("rotulos", False, resumo, problems=problemas)
    return CheckResult("rotulos", True, resumo)
