"""Gate de caminhos: todo caminho citado em crase resolve no disco, ou o texto diz por que não.

O `skills` já confere caminho citado dentro de `SKILL.md`; as páginas publicadas, o planejamento e o
`AGENTS.md` citavam caminho sem essa conferência. O resultado era o que a medição mostrou: citação de
`wyd-docs/gate.sh` depois de o script sair, de `requirements.txt` depois do `uv.lock`, de
`test_skill_contract.py` depois de os testes mudarem de árvore. Nada disso quebrava link, porque
caminho em crase não é link: quebrava a instrução de quem ia executar o comando.

Uma citação entra quando:

1. está em crase, em página publicada (`wyd-docs/docs/**`), em página do planejamento
   (`planejamento-1.0.0/**/*.md`) ou no `AGENTS.md`;
2. tem cara de caminho — duas ou mais partes separadas por barra (`CARA_DE_CAMINHO`) —, sem
   placeholder (`<x>`, `{x}`, `...`);
3. não termina em `/`: pasta não é arquivo, e o planejamento cita pasta reservada que ainda não
   existe;
4. o primeiro segmento é pasta do topo do repositório (`crates`, `wyd-ops`, `planejamento-1.0.0`…);
   o que começa por outra coisa (`foo/bar` de exemplo, `https://…`) não é caminho deste repositório;
5. o caminho é versionado. `target/` é artefato de build, `deprecated/` é a árvore legada e
   `wyd-client/files/` é payload local: os três são ignorados pelo git, existem na máquina de quem
   buildou e não existem no container. Medir isso daria veredito diferente por ambiente — a mesma
   árvore no `fast` e no `gate full` do CI.

Resolução em quatro raízes, porque a citação é escrita da página, não da raiz:

1. a raiz do repositório — `crates/wyd-db/src/lib.rs`, `Makefile`;
2. `planejamento-1.0.0/` — `wyd-db/lacunas.md`, `wyd-ops/src/wyd_ops/docs/build.py`;
3. `wyd-docs/` — `redirects.tsv`, `mkdocs.yml`;
4. `wyd-docs/docs/sistemas/<primeiro>/<resto>` — a página publicada cita `wyd-db/convencoes.md` e
   quer dizer a convenção do próprio sistema; a forma `wyd-db/docs/convencoes.md` também resolve,
   com `docs/` removido do resto.

O texto decide o que ainda não existe — **sem isenção por prefixo**. `crates/**` planejado não passa
só por estar sob `crates/`: caminho ausente só é aceito quando o próprio trecho declara a ausência
(`planejado`, `previsto`, `não existe`, `removido`, `esqueleto`…) ou quando a frase/seção é anterior à
medição do censo (registro datado, com a data impressa no detalhe). Uma isenção por prefixo esconderia
justamente o erro que originou o check: `crates/wyd-db/src/migrate.rs` citado como se existisse.

Isenção sai em `--details` como `ignorado`, com o motivo: nada passa em silêncio. Falha (exit 1)
imprime `arquivo:linha` do caminho que não resolve.

Uso:
    python -m wyd_ops gate check caminhos --root . --details
"""

from __future__ import annotations

import re

from ..documentacao import DOCS, PLANEJAMENTO, paginas_publicadas
from ..model import CheckResult
from ..workspace import Workspace
from . import _texto
from .censos import PENDENCIAS
from .skills import CARA_DE_CAMINHO, CITACAO_CAMINHO, PLACEHOLDER, SEM_ARQUIVO

# Ausência declarada no próprio trecho: o que o `SEM_ARQUIVO` das skills cobre mais o vocabulário do
# planejamento (`previsto`, `esqueleto`, `reservado`, `ainda não`). Sem uma destas marcas, caminho
# ausente é ponteiro morto, inclusive sob `crates/`.
AUSENTE = re.compile(
    rf"{SEM_ARQUIVO.pattern}|previst|esqueleto|reservad|não implementad|ainda não|a criar|futur|ausente",
    re.IGNORECASE,
)

RAIZES = ("wyd-docs",)


def _corte(ws: Workspace) -> str | None:
    """Data da última medição do censo: citação anterior a ela é registro, não instrução."""
    arquivo = ws.root / PENDENCIAS
    if not arquivo.is_file():
        return None
    datas = _texto.DATA_RE.findall(ws.read(arquivo))
    return max(datas) if datas else None


def candidatos(raiz, citado: str, sistemas: set[str]):
    """As quatro raízes de resolução, na ordem em que a citação é escrita."""
    primeiro, _, resto = citado.partition("/")
    caminhos = [raiz / citado, raiz / PLANEJAMENTO / citado]
    caminhos += [raiz / base / citado for base in RAIZES]
    if primeiro in sistemas:
        publicadas = raiz / DOCS / primeiro
        caminhos.append(publicadas / resto)
        if resto.startswith("docs/"):
            caminhos.append(publicadas / resto[len("docs/") :])
    return caminhos


def _fora_do_repositorio(citado: str) -> bool:
    """Árvore que o git ignora: build, legado e payload do cliente. Não é arquivo do repositório."""
    partes = citado.split("/")
    return (
        "target" in partes
        or partes[0] == "deprecated"
        or partes[:2] == ["wyd-client", "files"]
        or partes[0] == "site"
    )


def _sistemas(raiz) -> set[str]:
    """Nome de sistema: pasta publicada ou pasta do planejamento — o primeiro segmento de
    `wyd-db/lacunas.md` também é raiz de resolução, não só pasta do topo."""
    nomes: set[str] = set()
    for base in (raiz / DOCS, raiz / PLANEJAMENTO):
        if base.is_dir():
            nomes |= {filho.name for filho in base.iterdir() if filho.is_dir()}
    return nomes


def _paginas(ws: Workspace):
    yield from paginas_publicadas(ws)
    agentes = ws.root / "AGENTS.md"
    if agentes.is_file():
        yield agentes


def _conferir(ws: Workspace):
    raiz = ws.root
    topo = {filho.name for filho in raiz.iterdir() if filho.is_dir()}
    sistemas = _sistemas(raiz)
    corte = _corte(ws)
    problemas: list[str] = []
    detalhes: list[str] = []
    resolvidas = 0
    declaradas = 0
    datadas = 0
    for pagina in _paginas(ws):
        relativo = pagina.relative_to(raiz).as_posix()
        pilha: list[tuple[int, str | None]] = []
        for numero, linha in _texto.linhas_logicas(ws.read(pagina)):
            if linha.startswith("#"):
                nivel = len(linha) - len(linha.lstrip("#"))
                while pilha and pilha[-1][0] >= nivel:
                    pilha.pop()
                achado_data = _texto.DATA_RE.search(linha)
                pilha.append((nivel, achado_data.group(1) if achado_data else None))
                continue
            data_secao = _texto.data_da_secao(pilha)
            for achado in CITACAO_CAMINHO.finditer(linha):
                citado = achado.group(1).strip()
                if not CARA_DE_CAMINHO.match(citado) or PLACEHOLDER.search(citado):
                    continue
                if citado.endswith("/"):
                    continue
                if _fora_do_repositorio(citado):
                    continue
                primeiro = citado.split("/", 1)[0]
                if primeiro not in topo and primeiro not in sistemas:
                    continue
                if any(ws.exists(caminho) for caminho in candidatos(raiz, citado, sistemas)):
                    resolvidas += 1
                    continue
                local = f"{relativo}:{numero}"
                if AUSENTE.search(linha):
                    marca = AUSENTE.search(linha).group(0).strip()
                    declaradas += 1
                    detalhes.append(
                        f"ignorado {local}: cita `{citado}` — ausência declarada (`{marca}`)"
                    )
                    continue
                isento = _texto.isencao_por_data(linha, achado.start(), data_secao, corte)
                if isento:
                    origem, data = isento
                    datadas += 1
                    motivo = (
                        f"data na frase ({data})" if origem == "frase" else f"seção datada {data}"
                    )
                    detalhes.append(f"ignorado {local}: cita `{citado}` — {motivo}")
                    continue
                problemas.append(
                    f"{local}: cita o caminho `{citado}`, que não resolve na raiz, em "
                    f"`{PLANEJAMENTO}/`, em `wyd-docs/` nem em `{DOCS}/<sistema>/`; caminho morto "
                    "em página é orientação podre — se o arquivo é planejado ou não existe, diga "
                    "isso no próprio trecho, com data se for registro"
                )
    return problemas, detalhes, (resolvidas, declaradas, datadas)


def run(ws: Workspace) -> CheckResult:
    try:
        problemas, detalhes, (resolvidas, declaradas, datadas) = _conferir(ws)
    except OSError as erro:
        return CheckResult("caminhos", False, f"erro ao ler o repositório: {erro}")
    total = resolvidas + declaradas + datadas + len(problemas)
    resumo = (
        f"{total} citação(ões) de caminho conferida(s): {resolvidas} resolvida(s), "
        f"{declaradas} declarada(s) ausente(s)/planejada(s), {datadas} isenta(s) por data; "
        f"{len(problemas)} reprovada(s)"
    )
    if problemas:
        return CheckResult("caminhos", False, resumo, problems=problemas, details=detalhes)
    return CheckResult("caminhos", True, resumo, details=detalhes)
