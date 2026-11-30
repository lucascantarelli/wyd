#!/usr/bin/env python3
r"""Política de pin do repositório: action de terceiro por SHA e imagem de terceiro por digest.

Referência móvel é o defeito que o Dependabot não cobre: `uses: org/action@v4` executa o que a tag
apontar no dia, e `FROM imagem:tag` puxa o que o registro servir hoje. Este domínio é a regra que até
2026-11-30 vivia no script de CI `check-pins.sh`: ele passou a rodar no `gate fast`, então a violação
aparece antes do push, e não só no job `pinos` depois dele.

O que ele mede, sem rede e sem `git`:

1. **actions** — todo `uses:` de `.github/` (workflow, action composta, qualquer arquivo da árvore)
   precisa terminar em `@` + 40 hex. A action local (`./.github/actions/...`) fica fora: ela é deste
   commit, não de um terceiro.
2. **imagens** — toda referência de imagem em `*Dockerfile` (`FROM`) e em `docker-compose*.yml`
   (`image:`) precisa terminar em `@sha256:` + 64 hex. Alias de estágio (`FROM build`) não é imagem
   de registro e fica fora.
3. **imagem citada no workflow** — a linha de continuação de `docker run`/`docker pull` que traz
   `registro/repositório:tag` também é conferida: é por ali que actionlint e afins entram no run.

Ficam fora da medida, e por isso não reprovam:

- **imagem deste repositório** (`wyd/<nome>` e `ghcr.io/<dono>/wyd-docs`): a tag delas é o contrato de
  publicação, não pin de supply chain;
- **arquivo de terceiro baixado e legado**: a varredura poda `deprecated/`, `target/`, `.venv/`,
  `node_modules/`, `site/`, `.build/` e `wyd-client/files/`, que não são código deste repositório.

Falha lista `arquivo:linha: motivo`; exit 1. A regra não mede frescor do digest — digest pinado
envelhece em silêncio, e quem confere isso é `images.yml` (`wyd-ops/scripts/ci/check-image-freshness.sh`),
que depende de rede e de `docker buildx` e por isso não entra no gate.

Uso:
    uv run --project wyd-ops wyd-ops gate check pinos --root .
"""

from __future__ import annotations

import os
import re
from dataclasses import dataclass
from pathlib import Path, PurePosixPath

from ..model import CheckResult
from ..workspace import Workspace

GITHUB = ".github"
WORKFLOWS = ".github/workflows"

IGNORAR = {
    ".git",
    "deprecated",
    "target",
    "node_modules",
    ".venv",
    ".pytest_cache",
    "__pycache__",
    ".build",
    "site",
    ".next",
    ".tmp",
    ".freebuff",
    "coverage",
    "dist",
    "out",
}
# Cliente baixado: centenas de megabytes que nunca tiveram Dockerfile.
LEGADO_CLIENTE = "wyd-client/files"

USES = re.compile(r"uses:\s*(\S+)")
SHA_DE_ACTION = re.compile(r"@[0-9a-f]{40}$")
FROM = re.compile(r"^\s*FROM\s+(?:--\S+\s+)*(\S+)", re.IGNORECASE)
IMAGEM_DE_COMPOSE = re.compile(r"^\s*image:\s*[\"']?([^\"'\s]+)")
IMAGEM_DE_WORKFLOW = re.compile(r"^\s+(\S+/\S+:\S+)")
DIGEST = re.compile(r"@sha256:[0-9a-f]{64}$")
# Imagem publicada por este repositório: `wyd/<nome>` e `ghcr.io/<dono>/wyd-docs`.
PROPRIA = re.compile(r"^(?:ghcr\.io/[A-Za-z0-9_.-]+/wyd-docs|wyd/[a-z0-9-]+)(?::|$)")


@dataclass(frozen=True)
class Referencia:
    """Uma referência encontrada: onde está, o que diz e de que tipo é."""

    arquivo: str
    linha: int
    valor: str
    tipo: str


def _arquivos(root: Path, base: str, padrao: str = "*") -> list[Path]:
    """Arquivos de `base` podados pelas árvores que não são código deste repositório."""
    inicio = root / base
    if not inicio.is_dir():
        return []
    encontrados: list[Path] = []
    for pasta, subpastas, arquivos in os.walk(inicio):
        atual = Path(pasta)
        rel = PurePosixPath(atual.relative_to(root).as_posix())
        subpastas[:] = [
            nome for nome in subpastas if nome not in IGNORAR and f"{rel}/{nome}" != LEGADO_CLIENTE
        ]
        for nome in arquivos:
            if padrao != "*" and not nome.endswith(padrao.removeprefix("*")):
                continue
            encontrados.append(atual / nome)
    return sorted(encontrados, key=lambda caminho: caminho.as_posix())


def _linhas(ws: Workspace, caminho: Path, padrao: re.Pattern[str]) -> list[tuple[int, str]]:
    achados: list[tuple[int, str]] = []
    for numero, linha in enumerate(ws.read(caminho, errors="ignore").splitlines(), start=1):
        achado = padrao.search(linha)
        if achado:
            achados.append((numero, achado.group(1)))
    return achados


def _acoes(ws: Workspace) -> list[Referencia]:
    """`uses:` de toda a árvore de `.github/`, com a action local fora da medida."""
    referencias: list[Referencia] = []
    for caminho in _arquivos(ws.root, GITHUB):
        rel = caminho.relative_to(ws.root).as_posix()
        for numero, valor in _linhas(ws, caminho, USES):
            referencias.append(Referencia(rel, numero, valor, "action"))
    return referencias


def _imagens(ws: Workspace) -> list[Referencia]:
    """`FROM` de Dockerfile, `image:` de Compose e imagem citada em workflow."""
    referencias: list[Referencia] = []
    for caminho in _arquivos(ws.root, "."):
        nome = caminho.name
        rel = caminho.relative_to(ws.root).as_posix()
        if nome.endswith("Dockerfile"):
            for numero, valor in _linhas(ws, caminho, FROM):
                referencias.append(Referencia(rel, numero, valor, "imagem"))
        elif nome.startswith("docker-compose") and nome.endswith(".yml"):
            for numero, valor in _linhas(ws, caminho, IMAGEM_DE_COMPOSE):
                referencias.append(Referencia(rel, numero, valor, "imagem"))
    for caminho in _arquivos(ws.root, WORKFLOWS, "*.yml"):
        rel = caminho.relative_to(ws.root).as_posix()
        for numero, valor in _linhas(ws, caminho, IMAGEM_DE_WORKFLOW):
            referencias.append(Referencia(rel, numero, valor, "imagem"))
    return referencias


def _motivo(referencia: Referencia) -> str | None:
    """Motivo da reprovação, ou `None` quando a referência está dentro da política."""
    valor = referencia.valor
    if referencia.tipo == "action":
        if valor.startswith("./") or SHA_DE_ACTION.search(valor):
            return None
        return f"action sem SHA de 40 hex: {valor}"
    if PROPRIA.match(valor) or DIGEST.search(valor):
        return None
    if "/" not in valor and ":" not in valor:
        # Alias de estágio (`FROM build`) não é imagem de registro.
        return None
    return f"imagem sem digest: {valor}"


def _conferir(referencias: list[Referencia]) -> list[str]:
    problemas = [
        f"{referencia.arquivo}:{referencia.linha}: {motivo}"
        for referencia in referencias
        if (motivo := _motivo(referencia))
    ]
    return sorted(problemas)


def run(ws: Workspace) -> CheckResult:
    root = ws.root
    if not (root / GITHUB).is_dir():
        return CheckResult("pinos", False, f"não encontrei {GITHUB}/ em {root}")

    referencias = _acoes(ws) + _imagens(ws)
    problemas = _conferir(referencias)
    acoes = sum(1 for referencia in referencias if referencia.tipo == "action")
    imagens = len(referencias) - acoes
    resumo = (
        f"{acoes} referência(s) de action e {imagens} de imagem conferida(s); "
        f"{len(problemas)} problema(s)"
    )
    if problemas:
        return CheckResult("pinos", False, resumo, problems=problemas)
    return CheckResult("pinos", True, resumo)
