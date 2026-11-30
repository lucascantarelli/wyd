#!/usr/bin/env python3
r"""Política de pin do repositório: action de terceiro por SHA e imagem de terceiro por digest.

Referência móvel é o defeito que o Dependabot não cobre: `uses: org/action@v4` executa o que a tag
apontar no dia, e `FROM imagem:tag` puxa o que o registro servir hoje. A regra vive neste domínio, roda
no `gate fast` — antes do push — e no `gate full` do job `gate-docs`; não tem job próprio no CI.

O que mede, sem rede e sem `git`:

1. **actions** — todo `uses:` dos YAML de `.github/` precisa terminar em `@` + 40 hex. A action local
   (`./.github/actions/...`) fica fora: é deste commit, não de um terceiro.
2. **imagens** — `FROM` de `*Dockerfile` e `image:` de `docker-compose*.yml` precisa terminar em
   `@sha256:` + 64 hex. Alias de estágio (`FROM build`) não é imagem de registro.
3. **imagem puxada** — a referência que aparece num comando `docker run`/`docker pull` de workflow, na
   mesma linha ou nas continuações com `\`, inclusive com porta no registro
   (`registro:5000/repo:tag`). Linha de `run:` que só cita o formato, sem puxar imagem, não entra na
   medida.

Ficam fora, e por isso não reprovam: a imagem deste repositório (`wyd/<nome>` e
`ghcr.io/<dono>/wyd-docs`), cuja tag é o contrato de publicação; e as árvores que não são código deste
repositório (`deprecated/`, `target/`, `.venv/`, `node_modules/`, `.build/`, `site/`, `wyd-client/files/`).

Falha lista `arquivo:linha: motivo`; exit 1. A regra não mede frescor do digest — digest pinado
envelhece em silêncio, e quem confere isso é `images.yml`
(`wyd-ops/scripts/ci/check-image-freshness.sh`), que depende de rede e de `docker buildx`.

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
YAML = (".yml", ".yaml")
# Árvores que não são código deste repositório, podadas em qualquer nível (legado, build,
# ambiente) e a pasta do cliente baixado, podada só onde está.
PODAR_NOME = {".git", "deprecated", "target", "node_modules", ".venv", ".build", "site"}
PODAR_CAMINHO = {"wyd-client/files"}

USES = re.compile(r"uses:[ \t]*(\S+)")
SHA_DE_ACTION = re.compile(r"@[0-9a-f]{40}$")
FROM = re.compile(r"^[ \t]*FROM[ \t]+(?:--\S+[ \t]+)*(\S+)", re.IGNORECASE | re.MULTILINE)
IMAGEM_DE_COMPOSE = re.compile(r"^[ \t]*image:[ \t]*[\"']?([^\"'\s]+)", re.MULTILINE)
# O comando inteiro: a linha do verbo e as continuações de shell com `\`.
COMANDO_PUXAR = re.compile(r"docker[ \t]+(?:run|pull)\b(?:[^\n]*\\\n)*[^\n]*")
# `registro/repo[:tag][@digest]`, com porta opcional no registro (`registro:5000/repo:tag`).
IMAGEM = re.compile(r"^[\w][\w.-]*(?::\d+)?/[\w./-]+(?::[\w][\w.-]*)?(?:@sha256:[0-9a-f]{64})?$")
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


def _arquivos(root: Path, base: str, sufixos: tuple[str, ...] = ()) -> list[Path]:
    """Arquivos de `base`, sem descer nas árvores que não são código deste repositório."""
    inicio = root / base
    if not inicio.is_dir():
        return []
    encontrados: list[Path] = []
    for pasta, subpastas, arquivos in os.walk(inicio):
        atual = Path(pasta)
        rel = atual.relative_to(root).as_posix()
        subpastas[:] = [
            nome
            for nome in subpastas
            if nome not in PODAR_NOME and PurePosixPath(rel, nome).as_posix() not in PODAR_CAMINHO
        ]
        encontrados += [atual / nome for nome in arquivos if not sufixos or nome.endswith(sufixos)]
    return sorted(encontrados, key=lambda caminho: caminho.as_posix())


def _referencias(ws: Workspace, caminho: Path, padrao: re.Pattern[str], tipo: str) -> list[Referencia]:
    """Toda ocorrência de `padrao` no arquivo, com a linha de cada uma."""
    texto = ws.read(caminho, errors="ignore")
    rel = caminho.relative_to(ws.root).as_posix()
    return [
        Referencia(rel, texto.count("\n", 0, achado.start()) + 1, achado.group(1), tipo)
        for achado in padrao.finditer(texto)
    ]


def _acoes(ws: Workspace) -> list[Referencia]:
    """`uses:` dos YAML de `.github/`; a action local fica fora na hora de julgar."""
    return [
        referencia
        for caminho in _arquivos(ws.root, GITHUB, YAML)
        for referencia in _referencias(ws, caminho, USES, "action")
    ]


def _imagens_puxadas(ws: Workspace, caminho: Path) -> list[Referencia]:
    """Imagens de `docker run`/`docker pull`, na linha do comando ou nas continuações com `\\`."""
    texto = ws.read(caminho, errors="ignore")
    rel = caminho.relative_to(ws.root).as_posix()
    referencias: list[Referencia] = []
    for comando in COMANDO_PUXAR.finditer(texto):
        linha = texto.count("\n", 0, comando.start()) + 1
        for bruto in comando.group().split():
            token = bruto.strip("\"'").rstrip("\\")
            if "://" in token or "$" in token or not IMAGEM.match(token):
                continue
            referencias.append(Referencia(rel, linha, token, "imagem"))
    return referencias


def _imagens(ws: Workspace) -> list[Referencia]:
    """`FROM` de Dockerfile, `image:` de Compose e imagem puxada por workflow."""
    referencias: list[Referencia] = []
    for caminho in _arquivos(ws.root, "."):
        nome = caminho.name
        if nome.endswith("Dockerfile"):
            referencias += _referencias(ws, caminho, FROM, "imagem")
        elif nome.startswith("docker-compose") and nome.endswith(YAML):
            referencias += _referencias(ws, caminho, IMAGEM_DE_COMPOSE, "imagem")
    for caminho in _arquivos(ws.root, WORKFLOWS, YAML):
        referencias += _imagens_puxadas(ws, caminho)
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


def run(ws: Workspace) -> CheckResult:
    root = ws.root
    if not (root / GITHUB).is_dir():
        return CheckResult("pinos", False, f"não encontrei {GITHUB}/ em {root}")

    referencias = _acoes(ws) + _imagens(ws)
    problemas = sorted(
        f"{referencia.arquivo}:{referencia.linha}: {motivo}"
        for referencia in referencias
        if (motivo := _motivo(referencia))
    )
    acoes = sum(1 for referencia in referencias if referencia.tipo == "action")
    resumo = (
        f"{acoes} referência(s) de action e {len(referencias) - acoes} de imagem conferida(s); "
        f"{len(problemas)} problema(s)"
    )
    if problemas:
        return CheckResult("pinos", False, resumo, problems=problemas)
    return CheckResult("pinos", True, resumo)
