"""Monta o site MkDocs 2.0.

O MkDocs 2.0 não tem plugin, hook nem configuração de Markdown: só existe um diretório de entrada
com Markdown, `templates/` e `assets/`. Este módulo monta esse diretório em `wyd-docs/.build/docs`
e chama o MkDocs.

Regra de fonte única: o site publica apenas `wyd-docs/docs/`, onde as páginas de cada sistema já
moram em `sistemas/<sistema>/`. O `planejamento-1.0.0/` não entra no build — é fonte de planejamento,
preservada no repositório.
"""

from __future__ import annotations

import asyncio
import html
import os
import shutil
import subprocess
import sys
import time
from dataclasses import dataclass, field
from pathlib import Path

from ..config import Settings
from ..console import log

IGNORAR = shutil.ignore_patterns("__pycache__", "*.pyc", "navegacao.html")
PASTAS_DE_APOIO = {"templates", "assets"}
TEMA = "tema"

ROTULOS = {
    "sistemas": "Sistemas",
    "contribuir": "Contribuir",
    "arquitetura": "Arquitetura",
    "specs": "Requisitos e especificações",
    "wire": "Fio",
    "payloads": "Payloads",
    "goldens": "Goldens",
    "referencia": "Referência",
    "guia": "Guia",
    "dicionario-dados": "Dicionário de dados",
    "migrations": "Migrations",
    "src": "Código",
    "tests": "Testes",
    "planos": "Planos",
    "devops": "DevOps",
    "roadmap": "Roadmap",
    "guia-desenvolvedor": "Guia do desenvolvedor",
    "guia-administrador": "Guia do administrador",
    "guia-teste": "Guia de teste",
    "guia-documentacao": "Guia de documentação",
    "guia-autor": "Guia do autor",
    "guia-operador": "Guia do operador",
    "adr": "Decisões (ADR)",
    "fluxos": "Fluxos",
    "estados": "Estados",
    "opcodes": "Opcodes",
    "alvos": "Alvos",
    "golden": "Goldens",
}


@dataclass
class BuildResult:
    ok: bool
    summary: str
    pages: int = 0
    redirects: int = 0
    problems: list[str] = field(default_factory=list)
    duration_ms: int = 0


def _bonito(nome: str) -> str:
    return nome.replace("-", " ").replace("_", " ").strip().capitalize()


def _titulo(caminho: Path, padrao: str) -> str:
    try:
        for linha in caminho.read_text(encoding="utf-8").splitlines():
            if linha.startswith("# "):
                return linha[2:].strip()
    except OSError:
        pass
    return padrao


def url_da_pagina(rel: str) -> str:
    """URL que o MkDocs 2.0 gera para o caminho relativo dentro da fonte."""
    partes = rel.split("/")
    nome = partes[-1]
    if nome.lower() in ("index.md", "readme.md"):
        pasta = "/".join(partes[:-1])
        return f"/{pasta}/" if pasta else "/"
    return "/" + "/".join(partes[:-1] + [Path(nome).stem.lower()]) + "/"


def _fontes(settings: Settings) -> list[tuple[Path, str]]:
    """`(origem, prefixo)` de cada fonte publicada, na ordem do site."""
    return [(settings.content, "")]


def _copiar_fonte(origem: Path, destino: Path, prefixo: str) -> None:
    alvo = destino / prefixo if prefixo else destino
    alvo.mkdir(parents=True, exist_ok=True)
    shutil.copytree(origem, alvo, dirs_exist_ok=True, ignore=IGNORAR)


def _copiar_tema(settings: Settings, destino: Path) -> None:
    """O tema vive fora da fonte e entra na montagem: `templates/` e `assets/`."""
    tema = settings.docs / TEMA
    if not tema.is_dir():
        raise ValueError(f"tema ausente: {tema}")
    templates = destino / "templates"
    templates.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(tema / "base.html", templates / "base.html")
    assets = destino / "assets"
    assets.mkdir(parents=True, exist_ok=True)
    for nome in ("estilo.css", "site.js", "mermaid.js"):
        shutil.copyfile(tema / nome, assets / nome)


def _paginas(base: Path) -> dict[str, str]:
    """`caminho relativo -> título` de cada página, fora das pastas de apoio."""
    paginas: dict[str, str] = {}
    for arquivo in sorted(base.rglob("*.md")):
        rel = arquivo.relative_to(base)
        if rel.parts and rel.parts[0] in PASTAS_DE_APOIO:
            continue
        padrao = "Visão geral" if rel.name == "index.md" else _bonito(rel.stem)
        paginas[rel.as_posix()] = _titulo(arquivo, padrao)
    return paginas


def _arvore(paginas: dict[str, str]) -> dict:
    raiz: dict = {}
    for rel, titulo in paginas.items():
        partes = rel.split("/")
        no = raiz
        for parte in partes[:-1]:
            no = no.setdefault(parte, {})
        no[partes[-1]] = {"url": url_da_pagina(rel), "titulo": titulo}
    return raiz


def _render(no: dict, raiz: bool = False) -> str:
    paginas = [(chave, valor) for chave, valor in no.items() if "url" in valor]
    pastas = [(chave, valor) for chave, valor in no.items() if "url" not in valor]
    paginas.sort(key=lambda par: (par[0] != "index.md", par[0].lower()))

    itens: list[str] = []
    for nome, pagina in paginas:
        if raiz and nome == "index.md":
            continue
        itens.append(
            f'<li><a href="{{{{ \'{pagina["url"]}\' | url }}}}">{html.escape(pagina["titulo"])}</a></li>'
        )
    for nome, sub in sorted(pastas, key=lambda par: par[0].lower()):
        rotulo = html.escape(ROTULOS.get(nome, _bonito(nome)))
        itens.append(f'<li class="grupo"><span>{rotulo}</span><ul>{_render(sub)}</ul></li>')
    return "".join(itens)


def renderizar_navegacao(base: Path) -> int:
    """Escreve `templates/navegacao.html` a partir da árvore e devolve o total de páginas."""
    paginas = _paginas(base)
    corpo = _render(_arvore(paginas), raiz=True)
    inicio = "<li><a href=\"{{ '/' | url }}\">Início</a></li>"
    destino = base / "templates" / "navegacao.html"
    destino.parent.mkdir(parents=True, exist_ok=True)
    destino.write_text(f'<ul class="lista">{inicio}{corpo}</ul>\n', encoding="utf-8")
    return len(paginas)


def _redirects(arquivo: Path) -> list[tuple[str, str]]:
    """Lê `origem<TAB>destino`; caminho relativo ao site, sem `.md` e sem barra inicial."""
    if not arquivo.exists():
        return []
    mapa: list[tuple[str, str]] = []
    for numero, linha in enumerate(arquivo.read_text(encoding="utf-8").splitlines(), 1):
        linha = linha.strip()
        if not linha or linha.startswith("#"):
            continue
        campos = [campo.strip() for campo in linha.split("\t")]
        if len(campos) != 2 or not all(campos):
            raise ValueError(f"redirects.tsv:{numero}: esperado origem<TAB>destino")
        origem, destino = (campo.strip("/").removesuffix(".md") for campo in campos)
        if not origem or not destino or ".." in Path(origem).parts or ".." in Path(destino).parts:
            raise ValueError(f"redirects.tsv:{numero}: caminho inválido")
        mapa.append((origem, destino))
    return mapa


def criar_stubs(base: Path, redirects: list[tuple[str, str]]) -> int:
    """Cria uma página-stub por origem: `meta refresh` + `canonical` para o destino."""
    for origem, destino in redirects:
        alvo = base / f"{origem}.md"
        if alvo.exists():
            raise ValueError(f"redirects.tsv: {origem} colide com página existente")
        alvo.parent.mkdir(parents=True, exist_ok=True)
        rel = os.path.relpath(base / destino / "index.html", base / origem).replace("\\", "/")
        alvo.write_text(
            f'<meta http-equiv="refresh" content="0; url={rel}">\n'
            f'<link rel="canonical" href="{rel}">\n\n'
            f"# Página movida\n\n"
            f"Esta página mudou de endereço: [ir para o novo endereço]({rel}).\n",
            encoding="utf-8",
        )
    return len(redirects)


def _comando_mkdocs(settings: Settings) -> list[str]:
    executavel = shutil.which("mkdocs")
    base = [executavel] if executavel else [sys.executable, "-m", "mkdocs"]
    return base + [
        "build",
        "--dir",
        str(settings.staging),
        "--output",
        str(settings.site),
    ]


def montar(settings: Settings) -> BuildResult:
    """Monta a área de trabalho e roda o MkDocs; devolve o resultado sem levantar exceção."""
    inicio = time.perf_counter()
    try:
        if not settings.content.is_dir():
            raise ValueError(f"fonte publicada ausente: {settings.content}")
        if settings.staging.exists():
            shutil.rmtree(settings.staging)
        settings.staging.mkdir(parents=True)
        for origem, prefixo in _fontes(settings):
            if not origem.is_dir():
                raise ValueError(f"fonte ausente: {origem}")
            _copiar_fonte(origem, settings.staging, prefixo)
        _copiar_tema(settings, settings.staging)
        paginas = renderizar_navegacao(settings.staging)
        stubs = criar_stubs(settings.staging, _redirects(settings.redirects))
    except (OSError, ValueError) as erro:
        return BuildResult(
            False,
            f"montagem falhou: {erro}",
            problems=[str(erro)],
            duration_ms=int((time.perf_counter() - inicio) * 1000),
        )

    log().debug("🧭 navegação gerada para %d páginas; %d redirect(s)", paginas, stubs)
    try:
        processo = subprocess.run(
            _comando_mkdocs(settings),
            cwd=settings.docs,
            capture_output=True,
            text=True,
            check=False,
        )
    except FileNotFoundError:
        return BuildResult(
            False,
            "MkDocs não encontrado",
            pages=paginas,
            redirects=stubs,
            problems=["MkDocs não encontrado: rode `uv sync` em wyd-ops"],
            duration_ms=int((time.perf_counter() - inicio) * 1000),
        )
    if processo.returncode != 0:
        detalhe = (processo.stderr or processo.stdout or "").strip()
        resumo = "MkDocs reprovou o build"
        if "PosixPath" in detalhe:
            # Limitação conhecida do 2.0.dev6: o build só roda em Linux/container.
            resumo = "MkDocs 2.0 exige Linux/container (PosixPath); use `make gate`"
        return BuildResult(
            False,
            resumo,
            pages=paginas,
            redirects=stubs,
            problems=[detalhe] if detalhe else [],
            duration_ms=int((time.perf_counter() - inicio) * 1000),
        )
    resumo = f"{paginas} páginas montadas"
    if stubs:
        resumo += f", {stubs} redirect(s)"
    return BuildResult(
        True,
        resumo,
        pages=paginas,
        redirects=stubs,
        duration_ms=int((time.perf_counter() - inicio) * 1000),
    )


async def montar_async(settings: Settings) -> BuildResult:
    """O `subprocess` do MkDocs libera a thread: o gate espera sem bloquear o laço."""
    return await asyncio.to_thread(montar, settings)
