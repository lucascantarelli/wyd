"""Pergunta: todo workflow e todo job que a documentação cita como existente está em `.github/workflows/`?

A documentação do CI cita arquivo e job pelo nome — `.github/workflows/ci.yml`, `full-workflow.yml`,
`gate-docs`. Quando o arquivo é renomeado ou o job agregador muda, o texto fica falso sem ninguém
reescrevê-lo: foi assim que `full-workflow.yml` e `security.yml` sobreviveram à centralização de
2026-11-26 e continuaram sendo lidos como estado atual.

O inventário sai do próprio diretório, lido por indentação — o gate não tem PyYAML:

- **arquivo** — todo `*.yml`/`*.yaml` de `.github/workflows/`, pelo nome;
- **job** — a chave de 2 espaços depois de `jobs:` e o `name:` de 4 espaços do job (o nome exibido,
  sem expressão de matriz: `notificar resultado` é como o relatório chama o job `notificar`).

Uma citação entra quando o token tem forma de YAML de workflow **e** o contexto a atribui:

1. **caminho** — `.github/workflows/<nome>` é sempre citação de workflow;
2. **nome que existe no diretório** — `` `ci.yml` `` sem barra conta onde aparecer: o nome está no
   inventário, então o texto fala daquele workflow mesmo sem escrever a palavra (`o job `cobertura`
   do `ci.yml``);
3. **nome com marca de registro** — `` `code.yml` `` e `` `full-workflow.yml` `` já saíram do
   diretório; entram quando a frase os trata como história (`então`, `antigo`, `removido`, `não
   existe`, `deixa de existir`), e a mesma marca os isenta. Sem marca e sem contexto, o nome volta a
   ser nome de arquivo qualquer (`O `code.yml` aparece aqui só como nome de arquivo`);
4. **nome solto com contexto** — `` `nome.yml` `` entra quando a frase cita `workflow`/`.github/workflows`
   ou quando continua uma enumeração já aberta por um nome classificado (`então `code.yml`, `ci-db.yml``);
   `docker-compose*.yml`, `dependabot.yml` e os formulários de `.github/ISSUE_TEMPLATE/` ficam fora
   porque a citação resolve para outro YAML do repositório, e `mkdocs.yml`/`compose.yaml` porque são
   YAML de outra natureza, sem arquivo versionado;
5. **job** — `` `gate-*` `` entra quando a frase fala de `job`, `check` ou `ruleset`; `make gate-fast` é
   comando, não nome de job, e por isso não conta.

Isenção, impressa em `--details` como `ignorado`: marca de registro na frase (`então`, `antigo`,
`removido`, `não existe`, `deixa de existir`, `futuro`, `proposto`, `planejado`, `substitui`,
`renomeado`) e data na frase ou na seção. Registro datado não é afirmação de que o arquivo existe hoje;
citação divergente sem nenhuma dessas marcas reprova com `arquivo:linha`.

Além do inventário, o domínio confere o **default da toolchain**: cada `inputs.toolchain.default` de
`.github/actions/*/action.yml` tem de ser igual ao `channel` de `rust-toolchain.toml`. A divergência não
quebra citação nenhuma, mas faz o CI instalar uma toolchain e baixar outra — foi o que aconteceu em
2026-11-29, com `setup-rust` em `1.100.0` e o arquivo em `1.100.1`. `action.yml` que não declara esse
input fica fora da contagem.

Uso:
    python -m gate check workflows --root .. --details   # a partir de wyd-docs/

Exit 0 quando toda citação existe ou está isenta e 1 em divergência ou diretório ilegível.
"""

from __future__ import annotations

import re
from pathlib import Path
from typing import NamedTuple

from ..model import CheckResult
from ..workspace import Workspace
from . import _texto

DIRETORIO = ".github/workflows"
PLANEJAMENTO = "planejamento-1.0.0"
EXTRAS = ("AGENTS.md", "README.md")

CAMINHO_RE = re.compile(r"\.github/workflows/([A-Za-z0-9_.-]+\.ya?ml)")
SPAN_YML_RE = re.compile(r"`([A-Za-z0-9_.-]+\.ya?ml)`")
SPAN_JOB_RE = re.compile(r"`(gate-[a-z0-9-]+)`")
CHAVE_JOB_RE = re.compile(r"^ {2}([A-Za-z0-9_.-]+):\s*$")
NOME_JOB_RE = re.compile(r"^ {4}name:\s*(.+?)\s*$")
JOBS_RE = re.compile(r"^jobs:\s*$")
# O composto `full-workflow.yml` não se autoqualifica: `workflow` precedido de hífen é nome, não contexto.
CONTEXTO_RE = re.compile(r"(?<![A-Za-z0-9_-])workflows?\b|\.github/workflows")
CONTEXTO_JOB_RE = re.compile(r"\b(?:jobs?|checks?|rulesets?)\b", re.IGNORECASE)
MARCA_RE = re.compile(
    r"\bent[ãa]o\b|\bantig[oa]\b|removid|deixa de existir|deixou de existir|deixa de ser|"
    r"n[ãa]o existe|n[ãa]o existia|\bfuturo\b|propost|planejad|previst|ser[áa]|substitu|"
    r"renomead|\bvirou\b|passou a",
    re.IGNORECASE,
)
# Distância máxima entre dois nomes da mesma enumeração (`então `code.yml`, `ci-db.yml`, …`).
JANELA_ENUMERACAO = 120
# YAML que não é workflow e não tem arquivo versionado: `mkdocs.yml` é configuração de site que o
# projeto decidiu não ter (AGENTS.md §9) e `compose.yaml` é o nome que o Compose procura. Citados pelo
# nome solto, ficam fora — inclusive quando a frase os trata como planejados.
OUTROS_YAML = frozenset({"mkdocs.yml", "compose.yaml"})
ACOES = ".github/actions"
TOOLCHAIN = "rust-toolchain.toml"
CANAL_RE = re.compile(r'^\s*channel\s*=\s*"([^"]+)"', re.MULTILINE)
ENTRADA_RE = re.compile(r"^ {2}([A-Za-z0-9_.-]+):\s*$")
DEFAULT_RE = re.compile(r'^ {4}default:\s*"?([^"\s]+)"?\s*$')


class Inventario(NamedTuple):
    """O que existe em `.github/workflows/`: arquivos, ids de job e nomes exibidos."""

    arquivos: tuple[str, ...]
    jobs: frozenset[str]
    nomes: frozenset[str]


def _jobs_da_arvore(texto: str) -> tuple[set[str], set[str]]:
    """Chaves de 2 espaços e `name:` de 4 espaços quando o bloco `jobs:` é o de coluna zero."""
    jobs: set[str] = set()
    nomes: set[str] = set()
    dentro = False
    for linha in texto.splitlines():
        if not dentro:
            if JOBS_RE.match(linha):
                dentro = True
            continue
        if linha.strip() and not linha.startswith((" ", "\t")):
            break
        chave = CHAVE_JOB_RE.match(linha)
        if chave:
            jobs.add(chave.group(1))
            continue
        nome = NOME_JOB_RE.match(linha)
        if nome:
            valor = nome.group(1).strip("\"'")
            # `cargo llvm-cov` gera `cobertura / ${{ matrix.crate }}`: expressão não identifica job.
            if valor and "${{" not in valor:
                nomes.add(valor)
    return jobs, nomes


def inventario(ws: Workspace) -> Inventario:
    base = ws.root / DIRETORIO
    if not ws.is_dir(base):
        raise RuntimeError(f"pasta ausente: {base}")
    arquivos = sorted(
        [pagina.name for pagina in ws.files(base, "*.yml")]
        + [pagina.name for pagina in ws.files(base, "*.yaml")]
    )
    if not arquivos:
        raise RuntimeError(f"nenhum workflow em {base}")
    jobs: set[str] = set()
    nomes: set[str] = set()
    for nome in arquivos:
        lidos, exibidos = _jobs_da_arvore(ws.read(base / nome, errors="ignore"))
        jobs |= lidos
        nomes |= exibidos
    return Inventario(tuple(arquivos), frozenset(jobs), frozenset(nomes))


def _paginas(ws: Workspace) -> list[Path]:
    """Planejamento inteiro mais as duas páginas de raiz que declaram o CI."""
    base = ws.root / PLANEJAMENTO
    if not ws.is_dir(base):
        raise RuntimeError(f"pasta ausente: {base}")
    paginas = list(ws.files(base, "*.md"))
    for extra in EXTRAS:
        caminho = ws.root / extra
        if ws.exists(caminho):
            paginas.append(caminho)
    return paginas


def _isencao(linha: str, inicio: int, data_secao: str | None) -> str | None:
    """Marca de registro ou data que transforma a citação em história, e não em estado atual."""
    frase = _texto.frase(linha, inicio)
    marca = MARCA_RE.search(frase)
    if marca:
        return f"marca de registro (`{marca.group(0).strip()}`)"
    datas = _texto.datas_que_qualificam(linha, inicio)
    if datas:
        return f"frase datada ({min(datas)})"
    if data_secao:
        return f"seção datada ({data_secao})"
    return None


def _defaults_de_toolchain(texto: str) -> list[tuple[int, str]]:
    """`inputs.toolchain.default` de um `action.yml`, lido por indentação — o gate não tem PyYAML."""
    achados: list[tuple[int, str]] = []
    entrada: str | None = None
    for numero, linha in enumerate(texto.splitlines(), 1):
        if linha and not linha.startswith((" ", "\t")):
            entrada = None
        else:
            chave = ENTRADA_RE.match(linha)
            if chave:
                entrada = chave.group(1)
                continue
        if entrada != "toolchain":
            continue
        valor = DEFAULT_RE.match(linha)
        if valor and valor.group(1):
            achados.append((numero, valor.group(1)))
    return achados


def conferir_toolchain(ws: Workspace) -> tuple[list[str], int, str | None]:
    """Problemas, defaults conferidos e canal declarado (None quando a árvore não dá para medir)."""
    arquivo = ws.root / TOOLCHAIN
    base = ws.root / ACOES
    if not ws.exists(arquivo) or not ws.is_dir(base):
        return [], 0, None
    achado = CANAL_RE.search(ws.read(arquivo, errors="ignore"))
    if not achado:
        return [f"{TOOLCHAIN}: sem `channel` legível"], 0, None
    canal = achado.group(1)
    problemas: list[str] = []
    conferidos = 0
    for action in ws.files(base, "action.yml"):
        rel = action.relative_to(ws.root).as_posix()
        for numero, valor in _defaults_de_toolchain(ws.read(action, errors="ignore")):
            conferidos += 1
            if valor != canal:
                problemas.append(
                    f"{rel}:{numero}: default da toolchain é {valor}, mas {TOOLCHAIN} declara {canal}"
                )
    return problemas, conferidos, canal


def verificar(
    ws: Workspace, inv: Inventario
) -> tuple[list[str], list[str], int, int]:
    """Problemas, isenções com motivo, citações de arquivo conferidas e de job conferidas."""
    problemas: list[str] = []
    isentas: list[str] = []
    arquivos_ok = 0
    jobs_ok = 0

    def avaliar(
        rel: str,
        numero: int,
        linha: str,
        inicio: int,
        escrito: str,
        existe: bool,
        data_secao: str | None,
        job: bool,
    ) -> None:
        nonlocal arquivos_ok, jobs_ok
        if existe:
            if job:
                jobs_ok += 1
            else:
                arquivos_ok += 1
            return
        motivo = _isencao(linha, inicio, data_secao)
        if motivo:
            isentas.append(f"{rel}:{numero}: {escrito} — isenta: {motivo}")
            return
        if job:
            problemas.append(
                f"{rel}:{numero}: cita o job {escrito}, que não é job de {DIRETORIO}/"
            )
        else:
            problemas.append(
                f"{rel}:{numero}: cita o workflow {escrito}, que não existe em {DIRETORIO}/"
            )

    for pagina in _paginas(ws):
        rel = pagina.relative_to(ws.root).as_posix()
        pilha: list[tuple[int, str | None]] = []
        for numero, linha in _texto.linhas_logicas(ws.read(pagina, errors="ignore")):
            if linha.startswith("#"):
                nivel = len(linha) - len(linha.lstrip("#"))
                while pilha and pilha[-1][0] >= nivel:
                    pilha.pop()
                achado = _texto.DATA_RE.search(linha)
                pilha.append((nivel, achado.group(1) if achado else None))
                continue
            if not any(chave in linha for chave in (".yml", ".yaml", "gate-")):
                continue
            data_secao = _texto.data_da_secao(pilha)
            for achado in CAMINHO_RE.finditer(linha):
                nome = achado.group(1)
                avaliar(
                    rel,
                    numero,
                    linha,
                    achado.start(),
                    f"`.github/workflows/{nome}`",
                    nome in inv.arquivos,
                    data_secao,
                    False,
                )
            classificados: list[int] = []
            for achado in SPAN_YML_RE.finditer(linha):
                nome = achado.group(1)
                if "/" in nome or nome in OUTROS_YAML:
                    continue
                if nome not in inv.arquivos:
                    frase = _texto.frase(linha, achado.start())
                    contexto = bool(CONTEXTO_RE.search(frase)) or bool(MARCA_RE.search(frase))
                    if not contexto:
                        contexto = any(
                            0 <= achado.start() - fim < JANELA_ENUMERACAO for fim in classificados
                        )
                    if not contexto:
                        continue
                    # O nome resolve para outro YAML do repositório (`.github/dependabot.yml`,
                    # `docker-compose.yml`): a frase pode citar workflow sem que esta citação seja um.
                    outro = ws.find(nome)
                    if outro is not None and outro.parent != ws.root / DIRETORIO:
                        continue
                classificados.append(achado.end())
                avaliar(
                    rel,
                    numero,
                    linha,
                    achado.start(),
                    f"`{nome}`",
                    nome in inv.arquivos,
                    data_secao,
                    False,
                )
            for achado in SPAN_JOB_RE.finditer(linha):
                if not CONTEXTO_JOB_RE.search(_texto.frase(linha, achado.start())):
                    continue
                nome = achado.group(1)
                avaliar(
                    rel,
                    numero,
                    linha,
                    achado.start(),
                    f"`{nome}`",
                    nome in inv.jobs or nome in inv.nomes,
                    data_secao,
                    True,
                )
    return problemas, isentas, arquivos_ok, jobs_ok


def run(ws: Workspace) -> CheckResult:
    try:
        inv = inventario(ws)
        problemas, isentas, arquivos_ok, jobs_ok = verificar(ws, inv)
        problemas_toolchain, defaults_ok, canal = conferir_toolchain(ws)
    except (RuntimeError, OSError) as erro:
        return CheckResult("workflows", False, f"erro ao medir: {erro}")
    problemas = problemas + problemas_toolchain
    resumo = (
        f"{len(inv.arquivos)} workflow(s), {len(inv.jobs)} job(s) em {DIRETORIO}/; "
        f"{arquivos_ok} citação(ões) de arquivo e {jobs_ok} de job conferida(s); "
        f"{len(isentas)} isenta(s)"
    )
    if canal is not None:
        resumo += (
            f"; {defaults_ok} default(s) de toolchain conferido(s) com {TOOLCHAIN} (canal {canal})"
        )
    if problemas:
        return CheckResult("workflows", False, resumo, problems=problemas, details=isentas)
    return CheckResult("workflows", True, resumo, details=isentas)
