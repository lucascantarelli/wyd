"""Monta o site Zensical.

O Zensical lê um `zensical.toml` e um diretório de Markdown. A configuração é única e versionada em
`wyd-docs/zensical.toml`; este módulo só prepara uma área de trabalho isolada em `wyd-docs/.build`
com uma cópia da fonte e os stubs de redirect, roda o build e publica o resultado em
`wyd-docs/site`.

Regra de fonte única: o site publica apenas `wyd-docs/docs/`, onde as páginas de cada sistema já
moram em `sistemas/<sistema>/`. O `planejamento-0.1.0/` não entra no build — é fonte de planejamento,
preservada no repositório.

Por que a cópia: os stubs de redirect (`redirects.tsv`) são páginas geradas e não podem sujar a
fonte; e o build precisa de um diretório de projeto próprio para que `docs_dir` e `site_dir`
continuem relativos à raiz do site, como no `zensical serve` local.
"""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
import time
from dataclasses import dataclass, field
from pathlib import Path

from ..config import Settings
from ..console import log

IGNORAR = shutil.ignore_patterns("__pycache__", "*.pyc")
PASTAS_DE_APOIO = {"assets"}
CONFIG = "zensical.toml"

# Decisões que este módulo materializa, com o id em `planejamento-0.1.0/wyd-docs/lacunas.md`:
# - `LPDOC-05`: uma árvore única, sem versão na URL — a cópia não gera `/1.0.0/`;
# - `LPDOC-10`: nenhum catálogo é gerado no build; a fonte é copiada como está;
# - `LPDOC-14`: não existe ponte de sintaxe; a página chega ao Zensical no formato em que foi escrita.


@dataclass
class BuildResult:
    ok: bool
    summary: str
    pages: int = 0
    redirects: int = 0
    problems: list[str] = field(default_factory=list)
    duration_ms: int = 0


def _paginas(base: Path) -> int:
    """Total de páginas publicadas: todo `.md` da fonte, fora das pastas de apoio."""
    total = 0
    for arquivo in base.rglob("*.md"):
        rel = arquivo.relative_to(base)
        if rel.parts and rel.parts[0] in PASTAS_DE_APOIO:
            continue
        total += 1
    return total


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


def _comando_zensical() -> list[str]:
    """O binário do ambiente; cai para `python -m zensical` quando ele não está no PATH."""
    executavel = shutil.which("zensical")
    base = [executavel] if executavel else [sys.executable, "-m", "zensical"]
    return base + ["build"]


def _preparar(settings: Settings) -> None:
    """Copia a fonte e o `zensical.toml` para `.build/`; nunca edita `docs/`."""
    if not settings.content.is_dir():
        raise ValueError(f"fonte publicada ausente: {settings.content}")
    if not settings.config.is_file():
        raise ValueError(f"configuração ausente: {settings.config}")
    if settings.build.exists():
        shutil.rmtree(settings.build)
    settings.build.mkdir(parents=True)
    shutil.copytree(settings.content, settings.staging, ignore=IGNORAR)
    shutil.copyfile(settings.config, settings.build / CONFIG)


def _chave(caminho: Path) -> str:
    """Chave de comparação de caminho: o Windows não distingue caixa."""
    return os.path.normcase(caminho.as_posix())


def _publicar(settings: Settings) -> list[str]:
    """Publica por sobrescrita e devolve os arquivos antigos que não puderam sair.

    Apagar `site/` antes de copiar quebra no Windows quando um servidor de prévia está com a pasta
    aberta (o diretório fica em uso e o `rmtree` falha). Sobrescrever mantém o diretório e só os
    arquivos que sobraram do build anterior são removidos; um deles preso por outro processo não
    derruba a publicação — sai no resumo.
    """
    origem = settings.build / "site"
    destino = settings.site
    if not destino.is_dir():
        shutil.copytree(origem, destino)
        return []

    novos = {_chave(arquivo.relative_to(origem)) for arquivo in origem.rglob("*") if arquivo.is_file()}
    for arquivo in origem.rglob("*"):
        rel = arquivo.relative_to(origem)
        alvo = destino / rel
        if arquivo.is_dir():
            alvo.mkdir(parents=True, exist_ok=True)
            continue
        alvo.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(arquivo, alvo)

    restantes: list[str] = []
    # Do mais fundo para o mais raso: arquivo novo mantido, arquivo obsoleto removido.
    for arquivo in sorted(destino.rglob("*"), key=lambda p: len(p.parts), reverse=True):
        if arquivo.is_dir() or _chave(arquivo.relative_to(destino)) in novos:
            continue
        try:
            arquivo.unlink()
        except OSError:
            # Windows: arquivo aberto por um servidor de prévia. O site novo já está no lugar.
            restantes.append(arquivo.relative_to(destino).as_posix())
    return restantes


def montar(settings: Settings) -> BuildResult:
    """Prepara a área de trabalho e roda o Zensical; devolve o resultado sem levantar exceção."""
    inicio = time.perf_counter()
    try:
        _preparar(settings)
        paginas = _paginas(settings.staging)
        stubs = criar_stubs(settings.staging, _redirects(settings.redirects))
    except (OSError, ValueError) as erro:
        return BuildResult(
            False,
            f"montagem falhou: {erro}",
            problems=[str(erro)],
            duration_ms=int((time.perf_counter() - inicio) * 1000),
        )

    log().debug("🧭 fonte preparada: %d páginas; %d redirect(s)", paginas, stubs)
    try:
        processo = subprocess.run(
            _comando_zensical(),
            cwd=settings.build,
            capture_output=True,
            text=True,
            check=False,
        )
    except FileNotFoundError:
        return BuildResult(
            False,
            "Zensical não encontrado",
            pages=paginas,
            redirects=stubs,
            problems=["Zensical não encontrado: rode `uv sync` em wyd-ops"],
            duration_ms=int((time.perf_counter() - inicio) * 1000),
        )
    if processo.returncode != 0:
        detalhe = (processo.stderr or processo.stdout or "").strip()
        return BuildResult(
            False,
            "Zensical reprovou o build",
            pages=paginas,
            redirects=stubs,
            problems=[detalhe] if detalhe else [],
            duration_ms=int((time.perf_counter() - inicio) * 1000),
        )

    try:
        restantes = _publicar(settings)
    except OSError as erro:
        return BuildResult(
            False,
            f"publicação falhou: {erro}",
            pages=paginas,
            redirects=stubs,
            problems=[str(erro)],
            duration_ms=int((time.perf_counter() - inicio) * 1000),
        )

    resumo = f"{paginas} páginas montadas"
    if stubs:
        resumo += f", {stubs} redirect(s)"
    if restantes:
        log().debug("🧹 %d arquivo(s) antigo(s) em uso: %s", len(restantes), ", ".join(restantes[:5]))
        resumo += f"; {len(restantes)} arquivo(s) antigo(s) em uso"
    return BuildResult(
        True,
        resumo,
        pages=paginas,
        redirects=stubs,
        duration_ms=int((time.perf_counter() - inicio) * 1000),
    )
