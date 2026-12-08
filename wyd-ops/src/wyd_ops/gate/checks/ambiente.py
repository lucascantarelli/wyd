#!/usr/bin/env python3
r"""Gate de ambiente: um modelo só, e o README documenta cada nome.

O dono do modelo é o `.env.example` da raiz; o `.env` real (ignorado pelo git) sai dele com
`cp .env.example .env` e o `make env` deriva o `wyd-portal/.env.local` que o Next.js lê. A
regra, então, é curta:

1. `.env.example` na raiz: toda linha de variável tem nome em maiúsculas e não há chave
   repetida;
2. todo nome que o código lê (`env::var`, constantes `*_ENV`, `process.env`, `os.environ`)
   aparece no modelo **e** entre crases no `README.md`;
3. todo nome do modelo é lido por algum código, Compose, workflow ou script — nome que
   ninguém lê sai do modelo;
4. `.env.example` em outro diretório reprova: modelo é um só (o portal recebe
   `wyd-portal/.env.local` gerado pelo `make env`).

O check não lê `.env` nem segue `deprecated/`, `target/`, `node_modules/` e `.next/`.
"""

from __future__ import annotations

import os
import re
from pathlib import Path

from ..model import CheckResult
from ..workspace import Workspace

MODELO = ".env.example"
README = "README.md"
SUFIXOS = {".rs", ".ts", ".tsx", ".js", ".jsx", ".mjs", ".sh", ".yml", ".yaml", ".py", ".toml"}
IGNORAR_DIRS = {
    ".git",
    ".next",
    ".ruff_cache",
    "__pycache__",
    "deprecated",
    "node_modules",
    "site",
    "target",
}
# Nomes que o projeto consome sem o prefixo `WYD_`.
NOMES_PROJETO = {
    "DATABASE_URL",
    "SESSION_SECRET",
    "TERMS_VERSION",
    "MFA_KEY",
    "MARKET_JOB_TOKEN",
}

LINHA_VARIAVEL_RE = re.compile(r"^([A-Za-z_][A-Za-z0-9_]*)=(.*)$")
LEITURA = (
    re.compile(r'env::var(?:_os)?\(\s*"([A-Z0-9_]+)"'),
    re.compile(r'(?:const|static)\s+\w+\s*:\s*&str\s*=\s*"([A-Z][A-Z0-9_]+)"'),
    re.compile(r"process\.env\.([A-Z0-9_]+)"),
    re.compile(r'process\.env\["([A-Z0-9_]+)"\]'),
    re.compile(r'os\.environ(?:\.get)?\[?"([A-Z0-9_]+)"'),
)


class Erro(Exception):
    """Falha fatal de leitura — arquivo ausente ou ilegível."""


def _arquivos(root: Path) -> list[Path]:
    encontrados: list[Path] = []
    for pasta, subpastas, nomes in os.walk(root):
        subpastas[:] = [n for n in subpastas if n not in IGNORAR_DIRS]
        for nome in nomes:
            caminho = Path(pasta) / nome
            if caminho.suffix in SUFIXOS or nome in {"Makefile", "Dockerfile"}:
                encontrados.append(caminho)
    return encontrados


def _chaves_modelo(root: Path, problemas: list[str]) -> list[str]:
    caminho = root / MODELO
    if not caminho.is_file():
        raise Erro(f"{MODELO}: arquivo ausente na raiz")
    chaves: list[str] = []
    try:
        texto = caminho.read_text(encoding="utf-8")
    except OSError as erro:
        raise Erro(f"{MODELO}: {erro}") from erro
    for linha in texto.splitlines():
        if not linha or linha.lstrip().startswith("#"):
            continue
        achado = LINHA_VARIAVEL_RE.match(linha)
        if not achado:
            problemas.append(f"{MODELO}: linha fora do formato NOME=valor: {linha[:40]}")
            continue
        nome = achado.group(1)
        if nome != nome.upper():
            problemas.append(f"{MODELO}: nome fora do padrão maiúsculo: {nome}")
            continue
        if nome in chaves:
            problemas.append(f"{MODELO}: chave repetida: {nome}")
            continue
        chaves.append(nome)
    return chaves


def _nomes_do_projeto(nome: str) -> bool:
    return nome.startswith("WYD_") or nome in NOMES_PROJETO


def _lidos(root: Path) -> set[str]:
    nomes: set[str] = set()
    for caminho in _arquivos(root):
        try:
            texto = caminho.read_text(encoding="utf-8", errors="ignore")
        except OSError:
            continue
        for padrao in LEITURA:
            nomes.update(n for n in padrao.findall(texto) if _nomes_do_projeto(n))
    return nomes


def _referenciados(root: Path) -> set[str]:
    referencias: set[str] = set()
    for caminho in _arquivos(root):
        if caminho.name.startswith(".env"):
            continue
        try:
            texto = caminho.read_text(encoding="utf-8", errors="ignore")
        except OSError:
            continue
        for palavra in re.findall(r"\b[A-Z][A-Z0-9_]{2,}\b", texto):
            referencias.add(palavra)
    return referencias


def conferir(root: Path) -> list[str]:
    """Devolve a lista de desvios entre o modelo, o código e o README."""
    problemas: list[str] = []
    chaves = _chaves_modelo(root, problemas)

    for caminho in root.rglob(MODELO):
        if caminho.parent == root or IGNORAR_DIRS & set(caminho.relative_to(root).parts):
            continue
        rel = caminho.relative_to(root).as_posix()
        problemas.append(f"{rel}: modelo duplicado; o dono é o {MODELO} da raiz")

    lidos = _lidos(root)
    for nome in sorted(lidos):
        if nome not in chaves:
            problemas.append(f"{MODELO}: falta `{nome}`, que o código lê")

    readme = root / README
    if not readme.is_file():
        problemas.append(f"{README}: arquivo ausente")
    else:
        texto = readme.read_text(encoding="utf-8", errors="ignore")
        for nome in chaves:
            if f"`{nome}`" not in texto:
                problemas.append(f"{README}: `{nome}` do {MODELO} não está documentada")

    referencias = _referenciados(root)
    for nome in chaves:
        if nome not in referencias:
            problemas.append(f"{MODELO}: `{nome}` não é lida por código, Compose nem workflow")
    return problemas


def run(ws: Workspace) -> CheckResult:
    root = ws.root
    if not (root / "planejamento-0.1.0").is_dir():
        return CheckResult("ambiente", False, f"não encontrei planejamento-0.1.0/ em {root}")
    try:
        problemas = conferir(root)
    except Erro as erro:
        return CheckResult("ambiente", False, str(erro))

    chaves = _chaves_modelo(root, [])
    resumo = (
        f"{len(chaves)} variável(is) no {MODELO}; {len(_lidos(root))} lida(s) pelo código; "
        f"{len(problemas)} desvio(s)"
    )
    if problemas:
        return CheckResult("ambiente", False, resumo, problems=problemas)
    return CheckResult("ambiente", True, resumo)
