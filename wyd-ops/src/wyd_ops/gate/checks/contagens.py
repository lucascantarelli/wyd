#!/usr/bin/env python3
"""Gate de contagens da série 1.0.0: mede dos arquivos e confere o que os dashboards citam.

Medidas (fontes independentes):

1. soma da coluna `Tab.` de `migrations-checklist.md` §2;
2. arquivos da série: linhas de §2 e nomes `NNNN-*.sql` distintos em `plano-migrations.md`;
3. tabelas: `CREATE TABLE` em `ddl-confirmado.md`;
4. páginas do site: todo `.md` de `wyd-docs/docs/`, a árvore que o build publica.
5. censo por estado: `aceito`, `proposto` e sem linha de estado nas duas árvores da
   documentação — site publicado e `planejamento-1.0.0/<sistema>/docs/` —, com o total,
   a separação entre páginas publicadas e de planejamento e as exceções declaradas.
6. **páginas de issue** — arquivos `WYD*.md` de cada `docs/roadmap/`, sem `roadmap.md`, `fases.md`
   nem `index.md`; `status-planejamento.md` cita o total, um dashboard cita o do próprio sistema.
7. **fatias** — no dashboard, as páginas de issue do sistema, inclusive `ADM-nn` no `wyd-admin`
   (`WYDADM-nn.md`); não há exceção de tabela.
8. **páginas escritas** e **páginas no `wyd-db`** — páginas `.md` de `<sistema>/docs/`; a frase nomeia
   o sistema em `código` e a medida é a daquele sistema.
9. **fontes** — o total do censo, conferido na citação (`N páginas / N fontes`).
10. **páginas em `docs/` e por pasta** — `N páginas em `docs/`` confere com as páginas do sistema; cada
    item `**N na raiz**` / `**N em `<pasta>/`**` confere com a contagem recursiva daquela pasta. O total
    e a soma das pastas precisam fechar; pasta que não existe no sistema é ignorada.
11. **estrutura de pastas** — `(N sistemas)` confere com os `*/src/.gitkeep`; `docs/modulos.md em N
    sistemas` com os arquivos `docs/modulos.md` existentes.
12. **páginas de módulo** — são planejadas: a frase que cita `N páginas de módulo` precisa do marcador
    `planejadas`/`planejado`, senão reprova (o repositório não tem `docs/src/`).
13. **sistemas restantes** — `os N restantes` numa linha que fala de `docs/modulos.md` é
    (sistemas com dashboard) − (arquivos `docs/modulos.md`): o denominador é a lista de dashboards,
    a mesma que `_dashboards()` usa.
14. **planos com CI** — `todos os N planos declaram` confere com os `*/docs/planos/plano-de-testes.md`
    que citam CI/`integração contínua`/`github actions`, `cobertura` e `monitoramento`/`monitorar`.
15. **planos de teste por sistema** — `` `plano-de-testes.md` (nos|de) N sistemas`` confere com os
    arquivos `*/docs/planos/plano-de-testes.md` existentes (13).
16. **série WYDDB e fatias** — `N (páginas )?`WYDDB-nnn`` confere com as páginas de issue do `wyd-db`
    (40); `N por fatia` com o total de páginas de issue menos as do `wyd-db`; `nos N sistemas` numa
    linha com `por fatia` com os sistemas que têm página de fatia (11, sem `wyd-db` e sem `wyd-admin`).
17. **páginas de domínio e de migration** — `N páginas de domínio` confere com
    `docs/dicionario-dados/dominio-*.md`; `N páginas `NNNN-`` exige o marcador `planejadas`, porque
    `docs/migrations/` não existe no repositório.
18. **inventário de páginas/arquivos** — `alvos/*.md (N páginas)` confere com os arquivos de
    `<sistema>/tests/alvos/` e `specs/*.md (N páginas)` com os de `<sistema>/tests/specs/`; `N páginas,
    uma por arquivo|alvo` e `N arquivos em `src/migrate/`` exigem `planejadas`/`previsto`, porque essas
    pastas ainda não existem (`N páginas, uma por alvo` na linha de `alvos/*.md` é medida, não planejada). Linha de árvore (com `▲`) fica fora.

Percentual de alcançabilidade não é publicado: o check `links` confere link, âncora e
navegação lateral de cada página, mas não calcula a razão alcançáveis/total. Enquanto não houver essa
linha no gate, documento nenhum afirma percentual — e o status não repete “0 órfãos”.

Número que não é medível localmente — estado do board no GitHub — não é publicado como contagem: a
frase nomeia a fonte e a data da leitura e diz que o gate não a mede. Data entre parênteses na linha
(`(2026-11-22)`) marca registro histórico e a linha não reprova.

Regra das citações: **todo número `N tabelas` / `N arquivos` é da série** até ser classificado como de
outro dono em `OUTROS_DONOS`. A lista é curta, cada entrada nomeia o dono, e o que ela exclui é impresso
como `ignorado` — nenhuma citação some sem rastro. É o inverso de uma lista de marcadores: número novo
sem marcador **reprova** em vez de passar calado, e número alheio só passa porque foi classificado.

`N páginas` só conta quando a frase é do gate do site (`site passa com` / `passou com`): a mesma linha
pode citar páginas do dicionário, e medida histórica (“34 páginas montadas”) não é contagem atual.

O censo por estado é lido de `wyd-docs-1.0.0.md` §9.1 — o dono único do número — e reprova quando
qualquer uma das quatro grandezas (`aceito`, `proposto`, sem linha, fontes) diverge da montagem. Fonte
cujo estado não é editorial é exceção declarada em `CENSO_ESPECIAL`, impressa com o motivo; estado
fora de `aceito`/`proposto` sem exceção reprova.

Falha (exit 1) em divergência; exit 2 quando não dá para medir (arquivo ou pasta ausente).
Vive em `wyd-docs/` porque `planejamento-1.0.0/` é documentação e não aceita executável (AGENTS §5.6).

Uso:
    python -m gate check contagens --root ..   # a partir de wyd-docs/
"""

from __future__ import annotations

import re
from pathlib import Path
from typing import NamedTuple

from ..documentacao import (
    DOCS,
    PLANEJAMENTO,
    RASTREABILIDADE as RASTREABILIDADE_DB,
    SITE,
    docs_do_sistema,
    eh_publicada,
)
from ..model import CheckResult
from ..workspace import Workspace
from . import _texto

_WS: Workspace | None = None


def _ws() -> Workspace:
    if _WS is None:
        raise RuntimeError("contagens: Workspace não inicializado")
    return _WS

STATUS = "planejamento-1.0.0/status-planejamento.md"
CHECKLIST = "planejamento-1.0.0/wyd-db/migrations-checklist.md"
DDL = "planejamento-1.0.0/wyd-db/ddl-confirmado.md"
PLAN = "planejamento-1.0.0/wyd-db/plano-migrations.md"
ESTRUTURA = "wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md"
RASTREABILIDADE = RASTREABILIDADE_DB
CENSO = "planejamento-1.0.0/wyd-docs/wyd-docs-1.0.0.md"
RF_ID_RE = re.compile(r"\bRF-[A-Z][A-Z0-9]*-[0-9]{3}\b")
RNF_ID_RE = re.compile(r"\bRNF-[A-Z][A-Z0-9]*-[0-9]{3}\b")

CLAIM_RE = re.compile(r"([0-9]+)[ ]+(tabelas|arquivos)")
SITE_PAGE_RE = re.compile(
    r"(?:site passa com|passou com)[ ]+\*{0,2}[ ]*([0-9]+)[ ]*\*{0,2}[ ]*páginas"
)
PLAN_FILE_RE = re.compile(r"[0-9]{4}[-_][a-z0-9_-]+[.]sql")
ESTADO_RE = re.compile(r"^[\s>]*\*\*Estado:\*\*[ ]*([^\s(]+)", re.IGNORECASE)
CENSO_FONTES_RE = re.compile(
    r"censo das \*{0,2}([0-9]+)\*{0,2} p\u00E1ginas de documenta\u00E7\u00E3o"
)
ISSUE_PAGE_RE = re.compile(r"([0-9]+)\s+p\u00E1ginas de issue")
PAGINAS_FONTES_RE = re.compile(
    r"([0-9]+)\s+p\u00E1ginas montadas\s*/\s*([0-9]+)\s+p\u00E1ginas de documenta\u00E7\u00E3o"
)
FATIAS_RE = re.compile(r"([0-9]+)\s+fatias")
PAGINAS_ESCRITAS_RE = re.compile(r"([0-9]+)\s+p\u00E1ginas escritas")
PAGINAS_DB_RE = re.compile(r"([0-9]+)\s+p\u00E1ginas no `wyd-db`")
PAGINAS_CORPO_RE = re.compile(r"([0-9]+)\s+páginas com corpo em `docs/`")
SISTEMAS_GITKEEP_RE = re.compile(r"\(([0-9]+) sistemas\)")
COMPONENTES_RE = re.compile(r"componentes.md`? em ([0-9]+) sistemas")
INV_ARQUIVO_RE = re.compile(r"[0-9]+ páginas(?: planejadas)?, uma por (?:arquivo|alvo)")
INV_ALVOS_RE = re.compile(r"alvos/[*][.]md`[*][*] [(]([0-9]+) páginas")
INV_SPECS_RE = re.compile(r"specs/[*][.]md`[*][*] [(]([0-9]+) páginas")
INV_SRC_RE = re.compile(r"[0-9]+ arquivos em `src/migrate/`")
PREVISTO_RE = re.compile(r"previst|planejad", re.IGNORECASE)
DOMINIO_RE = re.compile(r"([0-9]+) páginas (?:de|por) domínio")
MIGRACAO_PAG_RE = re.compile(r"[0-9]+ páginas `NNNN[-_]")
PLANO_SISTEMAS_RE = re.compile(r"`plano-de-testes.md` (?:nos|de) ([0-9]+) sistemas")
WYDDB_PAGINAS_RE = re.compile(r"([0-9]+) (?:páginas )?`WYDDB-nnn`")
FATIA_SPLIT_RE = re.compile(r"([0-9]+) por fatia")
FATIA_SISTEMAS_RE = re.compile(r"nos ([0-9]+) sistemas")
MODULOS_RE = re.compile(r"`docs/modulos\.md` em ([0-9]+) sistemas")
PAGINAS_DOCS_RE = re.compile(r"([0-9]+) p\u00E1ginas em `docs/`")
# Linhas de inventário dos dashboards: a data na célula do comando é a proveniência da medição,
# não um retrato histórico — por isso são conferidas fora do filtro `HISTORICO_RE`.
PAGINAS_PLANEJAMENTO_ROW_RE = re.compile(
    r"^\|\s*Páginas de planejamento(?: escritas)?\s*\|\s*([0-9]+)"
)
PAGINAS_DOCS_ROW_RE = re.compile(r"^\|\s*Páginas em `?docs/`?\s*\|\s*([0-9]+)")
FOLDER_RE = re.compile(r"\*\*([0-9]+) (?:na raiz|em `([a-z0-9-]+)/`)\*\*")
PLANEJADO_RE = re.compile(r"planejad", re.IGNORECASE)
RESTANTES_RE = re.compile(r"os ([0-9]+) restantes")
PLANOS_CI_RE = re.compile(r"todos os ([0-9]+) planos declaram")
ORFAOS_RE = re.compile(r"0 órfãos")
MONTADAS_RE = re.compile(r"([0-9]+) páginas montadas")
MODULO_PAG_RE = re.compile(r"[0-9]+ p.ginas de m.dulo")
FONTES_RE = re.compile(r"([0-9]+)\s+p\u00E1ginas de documenta\u00E7\u00E3o")
PUBLICADAS_RE = re.compile(
    r"([0-9]+)\s+p\u00E1ginas publicadas\s*\+\s*([0-9]+)\s+de planejamento"
)
CENSO_UNIDADE_ANTIGA_RE = re.compile(
    r"[0-9]+\s+p\u00E1ginas\s*/\s*[0-9]+\s+fontes"
    r"|(?:censo\s+(?:das|de|com)\s+|[0-9]+\s+fontes\s+(?:no|do)\s+censo)"
    r"|[0-9]+\s+p\u00E1ginas(?:\s+montadas)?\s+e\s+[0-9]+\s+fontes(?=\s*(?:[.,;)]|$))"
)
FONTES_SIMPLES_RE = re.compile(r"[0-9]+\s+fontes\b")
PUBLICADAS_UNIDADE_RE = re.compile(r"([0-9]+)\s+p\u00E1ginas publicadas")
PLANEJAMENTO_UNIDADE_RE = re.compile(r"\+\s*([0-9]+)\s+de planejamento")
SISTEMA_NA_LINHA = re.compile(r"`(wyd-[a-z]+)`")
# Linha que declara medição de passada anterior: é registro histórico, não contagem atual.
HISTORICO_RE = re.compile(
    r"terceira passada|históric|Medido em 2026-\d\d-\d\d|Teto × escrito|medição de então|naquele|naquela|revista em 20\d\d-",
    re.IGNORECASE,
)
HISTORICO_DATA_RE = re.compile(r"\(20\d\d-\d\d-\d\d\)")

# Grandezas do censo de §9.1 e como cada uma é declarada na seção. O nome é a chave de `medido`.
CENSO_ESTADOS = (
    ("aceito", re.compile(r"([0-9]+)[ ]*`aceito`")),
    ("proposto", re.compile(r"([0-9]+)[ ]*`proposto`")),
    ("sem linha", re.compile(r"([0-9]+)[ ]+sem linha de estado")),
)

# Fonte publicada cujo estado não é editorial: entra no total de fontes, não no censo. Cada entrada
# nomeia o motivo, e o arquivo é impresso — nada some sem rastro.
CENSO_ESPECIAL = {
    "wyd-docs/docs/sistemas/wyd-db/dicionario-dados/gerado/index.md":
        "índice de navegação: o estado é a contagem de páginas escritas",
}

# Citações que NÃO são da série. Cada padrão isola o número com a unidade e o dono real, para não
# esconder outra citação da mesma linha. Tabela de exceções, não de marcadores: cresce só com prova.
OUTROS_DONOS = (
    (re.compile(r"[0-9]+[ ]+arquivos[ ]+Rust"), "crate Rust"),
    (re.compile(r"[0-9]+[ ]+tabelas[^|]*banco-catalogo"), "catálogo medido (`banco-catalogo.md`)"),
    (re.compile(r"[0-9]+[ ]+arquivos em `?src/(?:migrate|provision)/"), "arquivos de módulo do crate"),
    (re.compile(r"[0-9]+[ ]+arquivos[^|]*[.]gitkeep"), "inventário da pasta do sistema"),
    (re.compile(r"[0-9]+[ ]+arquivos[^|]*fora de `docs/`"), "arquivos do projeto do site (2026-11-19)"),
)


class Citacao(NamedTuple):
    arquivo: str
    linha: int
    valor: int
    unidade: str


class Erro(Exception):
    """Falha de leitura que impede medir — não é divergência de contagem."""


def ler(raiz: Path, relativo: str) -> str:
    caminho = raiz / relativo
    if not _ws().exists(caminho) or not caminho.is_file():
        raise Erro(f"arquivo ausente: {caminho}")
    return _ws().read(caminho)


def medir_checklist(raiz: Path) -> tuple[int, int]:
    """(arquivos, soma de `Tab.`) da tabela de §2, lida célula a célula."""
    arquivos = soma = 0
    for linha in ler(raiz, CHECKLIST).splitlines():
        celulas = [celula.strip() for celula in linha.strip().strip("|").split("|")]
        if len(celulas) < 3:
            continue
        numero, pagina, tabelas = celulas[:3]
        if not numero.isdigit() or not pagina.startswith("`") or ".md`" not in pagina:
            continue
        # `—` na coluna `Tab.` = arquivo sem tabela (seed bloqueado, view): conta como arquivo.
        if tabelas != "—" and not tabelas.isdigit():
            continue
        arquivos += 1
        if tabelas.isdigit():
            soma += int(tabelas)
    if not arquivos:
        raise Erro(f"{CHECKLIST}: nenhuma linha de arquivo em §2")
    return arquivos, soma


def medir_ddl(raiz: Path) -> int:
    return sum(1 for linha in ler(raiz, DDL).splitlines() if linha.startswith("CREATE TABLE "))


def medir_plano(raiz: Path) -> int:
    return len(set(PLAN_FILE_RE.findall(ler(raiz, PLAN))))


def _paginas_md(base: Path) -> int:
    return len(_ws().files(base, "*.md"))


def _docs_do_sistema(raiz: Path, sistema: str) -> list[Path]:
    """As duas árvores da documentação: o site publicado e o planejamento preservado."""
    existentes = docs_do_sistema(raiz, sistema)
    if not existentes:
        raise Erro(f"pasta de docs ausente: {raiz / DOCS / sistema}")
    return existentes


def medir_paginas_sistema(raiz: Path, sistema: str) -> int:
    return sum(len(_ws().files(base, "*.md")) for base in _docs_do_sistema(raiz, sistema))


def _paginas_issue(base: Path) -> int:
    return sum(
        1
        for arq in base.glob("*.md")
        if arq.name.startswith("WYD")
        and arq.name not in ("roadmap.md", "fases.md", "index.md")
    )


def medir_paginas_issue(raiz: Path, sistema: str | None = None) -> int:
    if sistema:
        return _paginas_issue(raiz / PLANEJAMENTO / sistema / "docs/roadmap")
    total = 0
    for base in sorted((raiz / PLANEJAMENTO).glob("*/docs/roadmap")):
        total += _paginas_issue(base)
    return total


def _conta_nome(raiz: Path, nome: str) -> int:
    achados: set[Path] = set()
    for raiz_docs in (raiz / DOCS, raiz / PLANEJAMENTO):
        for padrao in (f"*/{nome}", f"*/docs/{nome}"):
            achados.update(raiz_docs.glob(padrao))
    return len(achados)


def medir_pastas_gitkeep(raiz: Path) -> int:
    return sum(1 for _ in (raiz / PLANEJAMENTO).glob("*/src/.gitkeep"))


def medir_paginas_pasta(raiz: Path, sistema: str, pasta: str | None) -> int | None:
    """Páginas de uma pasta de `docs/`; `None` quando a pasta não pertence às docs."""
    total = 0
    encontrada = False
    for base in _docs_do_sistema(raiz, sistema):
        destino = base if pasta is None else base / pasta
        if not destino.is_dir():
            continue
        encontrada = True
        total += (
            len(_ws().files(destino, "*.md"))
            if pasta is not None
            else sum(1 for _ in destino.glob("*.md"))
        )
    return total if encontrada else None
def medir_planos_teste(raiz: Path) -> int:
    return sum(1 for _ in (raiz / PLANEJAMENTO).glob("*/docs/planos/plano-de-testes.md"))


def medir_sistemas_com_fatias(raiz: Path) -> int:
    """Sistemas com página de fatia: exclui o `wyd-db` (série `WYDDB-nnn`, contada à parte)."""
    total = 0
    for base in sorted((raiz / PLANEJAMENTO).glob("*/docs/roadmap")):
        if base.parent.parent.name == "wyd-db":
            continue
        if _paginas_issue(base) > 0:
            total += 1
    return total


def medir_planos_com_ci(raiz: Path) -> int:
    """Planos de teste que declaram CI, cobertura e monitoramento (as três grandezas da frase)."""
    padroes = (
        re.compile(r"(^|[^A-Za-z])CI([^A-Za-z]|$)|integração contínua|github actions", re.IGNORECASE),
        re.compile(r"cobertura", re.IGNORECASE),
        re.compile(r"monitoramento|monitorar", re.IGNORECASE),
    )
    total = 0
    for plano in sorted((raiz / PLANEJAMENTO).glob("*/docs/planos/plano-de-testes.md")):
        texto = _ws().read(plano)
        if all(padrao.search(texto) for padrao in padroes):
            total += 1
    return total


def medir_fatias(raiz: Path, sistema: str) -> int:
    return _paginas_issue(raiz / PLANEJAMENTO / sistema / "docs/roadmap")


def medir_paginas_projeto(raiz: Path, sistema: str) -> int:
    """Páginas do sistema no `planejamento-1.0.0/` — a documentação saiu para o site."""
    return len(_ws().files(raiz / PLANEJAMENTO / sistema, "*.md"))


def _checar_inventario_dashboards(raiz: Path) -> tuple[list[str], list[str]]:
    """Confere `Páginas de planejamento` e `Páginas em docs/` contra o `find` do sistema."""
    problemas: list[str] = []
    ok: list[str] = []
    for relativo, sistema in _dashboards(raiz):
        medido = {
            "páginas de planejamento": medir_paginas_projeto(raiz, sistema),
            "páginas em docs/": medir_paginas_sistema(raiz, sistema),
        }
        for numero, linha in enumerate(ler(raiz, relativo).splitlines(), start=1):
            for padrao, unidade in (
                (PAGINAS_PLANEJAMENTO_ROW_RE, "páginas de planejamento"),
                (PAGINAS_DOCS_ROW_RE, "páginas em docs/"),
            ):
                achado = padrao.search(linha)
                if not achado:
                    continue
                citado = int(achado.group(1))
                if citado != medido[unidade]:
                    problemas.append(
                        f"{relativo}:{numero}: cita {citado} {unidade}, medido {medido[unidade]}"
                    )
                else:
                    ok.append(f"{relativo}:{numero}: {citado} {unidade}")
    return problemas, ok


def _dashboards(raiz: Path) -> list[tuple[str, str]]:
    alvos: list[tuple[str, str]] = []
    for pasta in sorted((raiz / PLANEJAMENTO).glob("*/")):
        for arq in sorted(pasta.glob("*-1.0.0.md")):
            alvos.append((arq.relative_to(raiz).as_posix(), pasta.name))
    if not alvos:
        raise Erro("nenhum dashboard `<sistema>-1.0.0.md`")
    return alvos


def medir_paginas_site(raiz: Path) -> int:
    """Páginas que o build publica: a árvore real do site, medida no disco."""
    base = raiz / SITE
    if not base.is_dir():
        raise Erro(f"pasta de páginas ausente: {base}")
    return len(_ws().files(base, "*.md"))


def _estado(arquivo: Path) -> str | None:
    """Valor da linha `**Estado:**`, em minúsculas, ou `None` quando a página não tem a linha."""
    for linha in _ws().read(arquivo).splitlines():
        achado = ESTADO_RE.match(linha)
        if achado:
            return achado.group(1).lower()
    return None


def medir_censo(raiz: Path) -> tuple[dict[str, int], list[tuple[str, str]]]:
    """Censo por estado das fontes de sistema publicadas, mais as exceções declaradas.

    A pasta é a mesma que o build publica em `sistemas/<sistema>/`; as duas páginas próprias do
    site (`wyd-docs/docs/`) ficam fora, como declara `wyd-docs-1.0.0.md` §9.1.
    """
    bases = sorted((raiz / DOCS).glob("*/")) + sorted((raiz / PLANEJAMENTO).glob("*/docs"))
    bases = [base for base in bases if base.is_dir()]
    if not bases:
        raise Erro(f"nenhuma fonte de documentação em `{DOCS}/*`")
    contagem = {
        "aceito": 0,
        "proposto": 0,
        "sem linha": 0,
        "fontes": 0,
        "publicadas": 0,
        "planejamento": 0,
    }
    especiais: list[tuple[str, str]] = []
    for base in bases:
        for arquivo in _ws().files(base, "*.md"):
            relativo = arquivo.relative_to(raiz).as_posix()
            estado = _estado(arquivo)
            contagem["fontes"] += 1
            contagem["publicadas" if eh_publicada(raiz, arquivo) else "planejamento"] += 1
            if relativo in CENSO_ESPECIAL:
                if estado in ("aceito", "proposto"):
                    raise Erro(f"{relativo}: exceção de censo com estado editorial `{estado}`")
                especiais.append((relativo, CENSO_ESPECIAL[relativo]))
            elif estado is None:
                contagem["sem linha"] += 1
            elif estado in ("aceito", "proposto"):
                contagem[estado] += 1
            else:
                raise Erro(
                    f"{relativo}: estado `{estado}` fora de `aceito`/`proposto` e sem exceção em "
                    "CENSO_ESPECIAL"
                )
    return contagem, especiais


def _linhas_de_secao(raiz: Path, titulo: str) -> list[tuple[int, str]]:
    """Linhas (número, texto) da seção cujo cabeçalho começa por `titulo`, até a próxima heading."""
    dentro = False
    linhas: list[tuple[int, str]] = []
    for numero, linha in enumerate(ler(raiz, CENSO).splitlines(), start=1):
        if linha.startswith("#"):
            if dentro:
                break
            dentro = linha.startswith(titulo)
            continue
        if dentro:
            linhas.append((numero, linha))
    if not linhas:
        raise Erro(f"{CENSO}: seção `{titulo}` sem corpo")
    return linhas


def censo_declarado(raiz: Path) -> list[Citacao]:
    """As quatro grandezas declaradas em `wyd-docs-1.0.0.md` §9.1."""
    linhas = _linhas_de_secao(raiz, "### 9.1")
    declaradas: list[Citacao] = []
    unidades = CENSO_ESTADOS + (
        ("fontes", CENSO_FONTES_RE),
        ("publicadas", PUBLICADAS_UNIDADE_RE),
        ("planejamento", PLANEJAMENTO_UNIDADE_RE),
    )
    for unidade, padrao in unidades:
        for numero, linha in linhas:
            for achado in padrao.finditer(linha):
                declaradas.append(Citacao(CENSO, numero, int(achado.group(1)), unidade))
    faltando = {unidade for unidade, _ in CENSO_ESTADOS} | {
        "fontes",
        "publicadas",
        "planejamento",
    }
    faltando -= {declarada.unidade for declarada in declaradas}
    if faltando:
        raise Erro(f"{CENSO} §9.1: censo sem declaração de {', '.join(sorted(faltando))}")
    return declaradas


def _dono_alheio(linha: str, inicio: int, fim: int) -> str | None:
    """Dono declarado quando uma exceção cobre exatamente este número."""
    for padrao, dono in OUTROS_DONOS:
        for excecao in padrao.finditer(linha):
            if excecao.start() <= inicio and fim <= excecao.end():
                return dono
    return None


def citacoes(raiz: Path) -> tuple[list[Citacao], list[tuple[Citacao, str]]]:
    """Citações da série e citações ignoradas (com o dono declarado)."""
    da_serie: list[Citacao] = []
    ignoradas: list[tuple[Citacao, str]] = []
    for relativo, _ in _dashboards(raiz):
        for numero, linha in enumerate(ler(raiz, relativo).splitlines(), start=1):
            for achado in CLAIM_RE.finditer(linha):
                citacao = Citacao(relativo, numero, int(achado.group(1)), achado.group(2))
                dono = _dono_alheio(linha, achado.start(), achado.end())
                if dono:
                    ignoradas.append((citacao, dono))
                else:
                    da_serie.append(citacao)
            for achado in SITE_PAGE_RE.finditer(linha):
                da_serie.append(Citacao(relativo, numero, int(achado.group(1)), "páginas"))
    return da_serie, ignoradas


def _checar_arquivo(
    raiz: Path,
    relativo: str,
    sistema: str | None,
    fontes: int,
    paginas_site: int,
    publicadas: int,
    planejamento: int,
) -> tuple[list[str], list[str]]:
    """Confere as cita\u00E7\u00F5es de p\u00E1ginas/fatias de um dashboard ou do status."""
    problemas: list[str] = []
    ok: list[str] = []
    db_paginas = medir_paginas_sistema(raiz, "wyd-db")
    for numero, linha in enumerate(ler(raiz, relativo).splitlines(), start=1):
        if HISTORICO_RE.search(linha) or HISTORICO_DATA_RE.search(linha):
            continue
        if CENSO_UNIDADE_ANTIGA_RE.search(linha) or (
            "censo" in linha.lower() and FONTES_SIMPLES_RE.search(linha)
        ):
            problemas.append(
                f"{relativo}:{numero}: censo citado com a unidade antiga `fontes`; use "
                "`N páginas de documentação (N publicadas + N de planejamento)`"
            )
            continue
        citacoes: list[tuple[int, int, str]] = []
        achado = ISSUE_PAGE_RE.search(linha)
        if achado:
            alvo_issue = sistema
            if alvo_issue:
                citacoes.append(
                    (
                        int(achado.group(1)),
                        medir_paginas_issue(raiz, alvo_issue),
                        "p\u00E1ginas de issue",
                    )
                )
        achado = FATIAS_RE.search(linha)
        if achado:
            alvo = sistema
            if alvo is None:
                nome = SISTEMA_NA_LINHA.search(linha) or re.search(r"\b(wyd-[a-z]+)\b", linha)
                alvo = nome.group(1) if nome else None
            if alvo:
                citacoes.append((int(achado.group(1)), medir_fatias(raiz, alvo), "fatias"))
        achado = PAGINAS_ESCRITAS_RE.search(linha)
        if achado:
            nome = SISTEMA_NA_LINHA.search(linha)
            if nome:
                citacoes.append(
                    (
                        int(achado.group(1)),
                        medir_paginas_sistema(raiz, nome.group(1)),
                        "p\u00E1ginas escritas",
                    )
                )
        achado = PAGINAS_DB_RE.search(linha)
        if achado:
            citacoes.append((int(achado.group(1)), db_paginas, "p\u00E1ginas no `wyd-db`"))
        achado = PAGINAS_CORPO_RE.search(linha)
        if achado and sistema:
            citacoes.append(
                (
                    int(achado.group(1)),
                    medir_paginas_sistema(raiz, sistema),
                    "páginas com corpo em docs/",
                )
            )
        achado = PAGINAS_FONTES_RE.search(linha)
        if achado:
            citacoes.append((int(achado.group(1)), paginas_site, "p\u00E1ginas montadas"))
            citacoes.append((int(achado.group(2)), fontes, "p\u00E1ginas de documenta\u00E7\u00E3o"))
        elif "p\u00E1ginas" in linha:
            achado = FONTES_RE.search(linha)
            if achado:
                citacoes.append((int(achado.group(1)), fontes, "p\u00E1ginas de documenta\u00E7\u00E3o"))
        achado = PUBLICADAS_RE.search(linha)
        if achado:
            citacoes.append((int(achado.group(1)), publicadas, "p\u00E1ginas publicadas"))
            citacoes.append((int(achado.group(2)), planejamento, "p\u00E1ginas de planejamento"))

        achado = SISTEMAS_GITKEEP_RE.search(linha)
        if achado:
            citacoes.append(
                (int(achado.group(1)), medir_pastas_gitkeep(raiz), "sistemas com src/.gitkeep")
            )
        achado = COMPONENTES_RE.search(linha)
        if achado:
            citacoes.append(
                (
                    int(achado.group(1)),
                    _conta_nome(raiz, "arquitetura/componentes.md"),
                    "sistemas com componentes.md",
                )
            )
        achado = MODULOS_RE.search(linha)
        if achado:
            citacoes.append(
                (
                    int(achado.group(1)),
                    _conta_nome(raiz, "modulos.md"),
                    "sistemas com docs/modulos.md",
                )
            )
        achado = PAGINAS_DOCS_RE.search(linha)
        if achado and sistema:
            citacoes.append(
                (int(achado.group(1)), medir_paginas_sistema(raiz, sistema), "p\u00E1ginas em docs/")
            )
        if sistema:
            for pasta_valor, pasta_nome in FOLDER_RE.findall(linha):
                try:
                    medido_pasta = medir_paginas_pasta(raiz, sistema, pasta_nome or None)
                except Erro:
                    continue
                if medido_pasta is None:
                    continue
                citacoes.append(
                    (int(pasta_valor), medido_pasta, "p\u00E1ginas por pasta")
                )
        achado = RESTANTES_RE.search(linha)
        if achado and "modulos.md" in linha:
            restantes = len(_dashboards(raiz)) - _conta_nome(raiz, "modulos.md")
            citacoes.append((int(achado.group(1)), restantes, "sistemas restantes"))
        achado = MONTADAS_RE.search(linha)
        if achado:
            citacoes.append((int(achado.group(1)), paginas_site, "páginas montadas"))
        achado = PLANO_SISTEMAS_RE.search(linha)
        if achado:
            citacoes.append((int(achado.group(1)), medir_planos_teste(raiz), "planos de teste"))
        achado = WYDDB_PAGINAS_RE.search(linha)
        if achado:
            citacoes.append(
                (int(achado.group(1)), medir_paginas_issue(raiz, "wyd-db"), "páginas WYDDB")
            )
        achado = FATIA_SPLIT_RE.search(linha)
        if achado:
            fatias = medir_paginas_issue(raiz) - medir_paginas_issue(raiz, "wyd-db")
            citacoes.append((int(achado.group(1)), fatias, "páginas por fatia"))
        achado = FATIA_SISTEMAS_RE.search(linha)
        if achado and "por fatia" in linha:
            citacoes.append(
                (int(achado.group(1)), medir_sistemas_com_fatias(raiz), "sistemas com fatia")
            )
        achado = DOMINIO_RE.search(linha)
        if achado and sistema:
            dominios = sum(
                1
                for _ in (raiz / DOCS / sistema / "dicionario-dados").glob("dominio-*.md")
            )
            citacoes.append((int(achado.group(1)), dominios, "páginas de domínio"))
        if MIGRACAO_PAG_RE.search(linha) and not PLANEJADO_RE.search(linha):
            problemas.append(
                f"{relativo}:{numero}: páginas de migration sem o marcador de planejado "
                "(o `docs/migrations/` não existe)"
            )
        achado = INV_ALVOS_RE.search(linha)
        if achado and sistema:
            medido = len(list((raiz / PLANEJAMENTO / sistema / "tests/alvos").glob("*.md")))
            citacoes.append((int(achado.group(1)), medido, "páginas de alvo"))
        achado = INV_SPECS_RE.search(linha)
        if achado and sistema:
            medido = len(list((raiz / PLANEJAMENTO / sistema / "tests/specs").glob("*.md")))
            citacoes.append((int(achado.group(1)), medido, "páginas de spec"))
        if (
            INV_ARQUIVO_RE.search(linha)
            and "alvos/*.md" not in linha
            and not PLANEJADO_RE.search(linha)
            and "▲" not in linha
        ):
            problemas.append(
                f"{relativo}:{numero}: inventário de páginas sem o marcador de planejado"
            )
        if INV_SRC_RE.search(linha) and not PREVISTO_RE.search(linha):
            problemas.append(
                f"{relativo}:{numero}: inventário de arquivos de `src/` sem previsto/planejado"
            )
        if ORFAOS_RE.search(linha):
            problemas.append(
                f"{relativo}:{numero}: afirma 0 órfãos sem medição "
                "(nenhum gate publica alcançabilidade)"
            )
        achado = PLANOS_CI_RE.search(linha)
        if achado:
            citacoes.append((int(achado.group(1)), medir_planos_com_ci(raiz), "planos com CI"))
        if MODULO_PAG_RE.search(linha) and not PLANEJADO_RE.search(linha):
            if not linha.lstrip().startswith("|") and "\u25B2" not in linha:
                problemas.append(
                    f"{relativo}:{numero}: páginas de módulo sem o marcador de planejado"
                )
        for citado, medido, unidade in citacoes:
            if citado != medido:
                problemas.append(f"{relativo}:{numero}: cita {citado} {unidade}, medido {medido}")
            else:
                ok.append(f"{relativo}:{numero}: {citado} {unidade}")
    return problemas, ok


def _ids_unicos(base: Path, padrao: re.Pattern[str]) -> set[str]:
    ids: set[str] = set()
    if not _ws().is_dir(base):
        return ids
    for arquivo in _ws().files(base, "*.md"):
        ids.update(padrao.findall(_ws().read(arquivo)))
    return ids


def _checar_requisitos_tabela(raiz: Path) -> tuple[list[str], list[str]]:
    """Confere `N RF + N RNF` da tabela de estrutura com os IDs únicos das specs."""
    problemas: list[str] = []
    ok: list[str] = []
    for numero, linha in enumerate(ler(raiz, ESTRUTURA).splitlines(), start=1):
        celulas = [celula.strip() for celula in linha.strip().strip("|").split("|")]
        if len(celulas) < 4:
            continue
        sistema = re.fullmatch(r"`(wyd-[a-z]+)`", celulas[0])
        if not sistema:
            continue
        nome = sistema.group(1)
        evidencia = " | ".join(celulas[1:])
        rf = re.search(r"(\d+)\s+RF\b", evidencia)
        rnf = re.search(r"(\d+)\s+RNF\b", evidencia)
        if not rf or not rnf:
            continue
        base = raiz / PLANEJAMENTO / nome / "docs/specs"
        rf_medido = len(_ids_unicos(base, RF_ID_RE))
        rnf_medido = len(_ids_unicos(base, RNF_ID_RE))
        for rotulo, citado, medido in (
            ("RF", int(rf.group(1)), rf_medido),
            ("RNF", int(rnf.group(1)), rnf_medido),
        ):
            if citado != medido:
                problemas.append(
                    f"{ESTRUTURA}:{numero}: {nome} cita {citado} {rotulo}, "
                    f"mas {base.relative_to(raiz).as_posix()} tem {medido} IDs únicos"
                )
            else:
                ok.append(f"{ESTRUTURA}:{numero}: {nome} {citado} {rotulo}")
    return problemas, ok


def _celulas_tabela(linha: str) -> list[str]:
    return [celula.strip() for celula in linha.strip().strip("|").split("|")]


def _classificar_teste(celula: str) -> str:
    limpo = celula.strip()
    if limpo.startswith("—"):
        return "—"
    if re.search(r"`?V`?\s*$", limpo):
        return "V"
    if re.search(r"`?P`?\s*$", limpo):
        return "P"
    return "?"


def _checar_rastreabilidade(raiz: Path) -> tuple[list[str], list[str]]:
    """Confere as células `Teste`, `Página` e `Issue` da matriz contra as linhas de §2."""
    problemas: list[str] = []
    ok: list[str] = []
    linhas = ler(raiz, RASTREABILIDADE).splitlines()
    dentro = False
    cabecalho = False
    linhas_matriz: list[tuple[int, list[str]]] = []
    for numero, linha in enumerate(linhas, start=1):
        if linha.startswith("## 2."):
            dentro = True
            cabecalho = True
            continue
        if dentro and linha.startswith("## 3."):
            break
        if not dentro or not linha.lstrip().startswith("|"):
            continue
        celulas = _celulas_tabela(linha)
        if cabecalho:
            cabecalho = False
            continue
        if len(celulas) != 7 or not celulas[0].startswith("`"):
            continue
        if re.match(r"`(?:RF|RN|RNF|UC)-[A-Z]+-[0-9]{3}`", celulas[0]):
            linhas_matriz.append((numero, celulas))
    if not linhas_matriz:
        return [f"{RASTREABILIDADE}: matriz de §2 não encontrada"], []

    testes = {"V": 0, "P": 0, "—": 0, "?": 0}
    paginas: dict[str, int] = {}
    issues_com_numero = 0
    for _, celulas in linhas_matriz:
        testes[_classificar_teste(celulas[4])] += 1
        pagina = celulas[5]
        if pagina.startswith("—"):
            chave = "—"
        else:
            achado = re.search(r"`([^`]+\.md)`", pagina)
            chave = achado.group(1) if achado else pagina
        paginas[chave] = paginas.get(chave, 0) + 1
        if not celulas[6].startswith("—"):
            issues_com_numero += 1

    total = len(linhas_matriz)
    if total != 40:
        problemas.append(f"{RASTREABILIDADE}: matriz tem {total} linhas, esperado 40")
    if testes["?"]:
        problemas.append(
            f"{RASTREABILIDADE}: {testes['?']} célula(s) `Teste` sem V/P/— reconhecível"
        )

    vistos = {"teste": False, "pagina": False, "issue": False}
    for numero, linha in _texto.linhas_logicas("\n".join(linhas)):
        sem_asterisco = linha.replace("*", "")
        if "Células pendentes da matriz:" in linha:
            achado = re.search(r"Células pendentes da matriz:\s*(\d+)", sem_asterisco)
            if achado:
                vistos["teste"] = True
                citado = int(achado.group(1))
                if citado != testes["P"]:
                    problemas.append(
                        f"{RASTREABILIDADE}:{numero}: cita {citado} células pendentes, "
                        f"a coluna Teste tem {testes['P']} P"
                    )
                else:
                    ok.append(f"{RASTREABILIDADE}:{numero}: {citado} células pendentes")
        if "células de `Teste`" in linha:
            achado = re.search(r"(\d+)\s+das\s+(\d+)\s+células de `Teste`", linha)
            if achado:
                vistos["teste"] = True
                executadas, nao_dash = int(achado.group(1)), int(achado.group(2))
                if (executadas, nao_dash) != (testes["V"], testes["V"] + testes["P"]):
                    problemas.append(
                        f"{RASTREABILIDADE}:{numero}: cita {executadas} de {nao_dash} células "
                        f"Teste, medido {testes['V']} V de {testes['V'] + testes['P']} não-—"
                    )
                else:
                    ok.append(f"{RASTREABILIDADE}:{numero}: {executadas} V de {nao_dash}")
        achado = re.search(r"`V`\s*,\s*(\d+)\s*`P`\s*,\s*(\d+)\s*`—`", linha)
        if achado and "`V`" in linha:
            vistos["teste"] = True
            p, dash = int(achado.group(1)), int(achado.group(2))
            v = int(re.search(r"(\d+)\s*`V`", linha).group(1)) if re.search(r"(\d+)\s*`V`", linha) else -1
            if (v, p, dash) != (testes["V"], testes["P"], testes["—"]):
                problemas.append(
                    f"{RASTREABILIDADE}:{numero}: cita {v} V, {p} P, {dash} —, "
                    f"medido {testes['V']} V, {testes['P']} P, {testes['—']} —"
                )
            else:
                ok.append(f"{RASTREABILIDADE}:{numero}: {v} V, {p} P, {dash} —")
        if "linhas citam número remoto ou motivo declarado" in sem_asterisco:
            achado = re.search(r"(\d+)\s+apontam.*?(\d+)\s+dizem", sem_asterisco)
            if achado:
                vistos["issue"] = True
                com_numero, com_motivo = int(achado.group(1)), int(achado.group(2))
                if (com_numero, com_motivo) != (issues_com_numero, total - issues_com_numero):
                    problemas.append(
                        f"{RASTREABILIDADE}:{numero}: cita {com_numero} issues e {com_motivo} "
                        f"motivos, medido {issues_com_numero} e {total - issues_com_numero}"
                    )
                else:
                    ok.append(f"{RASTREABILIDADE}:{numero}: {com_numero} issues e {com_motivo} motivos")
        if "tests/alvos/sistema-" in linha or "não têm página" in linha:
            for alvo, rotulo in (
                ("sistema-pg", "sistema-pg"),
                ("sistema-sessoes", "sistema-sessoes"),
                ("sistema-stack-caps", "sistema-stack-caps"),
            ):
                padrao = re.search(
                    rf"\*\*(\d+)\*\*\s+(?:linhas apontam|aponta)\s+`tests/alvos/{alvo}\.md`",
                    linha,
                )
                if padrao:
                    vistos["pagina"] = True
                    citado = int(padrao.group(1))
                    medido = paginas.get(f"tests/alvos/{alvo}.md", 0)
                    if citado != medido:
                        problemas.append(
                            f"{RASTREABILIDADE}:{numero}: cita {citado} páginas {rotulo}, "
                            f"medido {medido}"
                        )
                    else:
                        ok.append(f"{RASTREABILIDADE}:{numero}: {citado} páginas {rotulo}")
            achado = re.search(r"\*\*(\d+)\*\*\s+não têm página", linha)
            if achado:
                vistos["pagina"] = True
                citado = int(achado.group(1))
                medido = paginas.get("—", 0)
                if citado != medido:
                    problemas.append(
                        f"{RASTREABILIDADE}:{numero}: cita {citado} linhas sem página, "
                        f"medido {medido}"
                    )
                else:
                    ok.append(f"{RASTREABILIDADE}:{numero}: {citado} linhas sem página")

    for chave, rotulo in (
        ("teste", "Teste"),
        ("pagina", "Página"),
        ("issue", "Issue"),
    ):
        if not vistos[chave]:
            problemas.append(
                f"{RASTREABILIDADE}: não publica uma contagem conferível da coluna {rotulo}"
            )
    return problemas, ok


class Medidas(NamedTuple):
    """O que a série conta, pelo contrato público: `hoje` compara sem copiar número."""

    arquivos: int
    tabelas: int
    fontes: int
    paginas_site: int
    publicadas: int
    planejamento: int


def medidas(ws: Workspace) -> Medidas:
    global _WS
    _WS = ws
    raiz = ws.root
    arquivos, tabelas = medir_checklist(raiz)
    censo, _ = medir_censo(raiz)
    return Medidas(
        arquivos,
        tabelas,
        censo["fontes"],
        medir_paginas_site(raiz),
        censo["publicadas"],
        censo["planejamento"],
    )


def run(ws: Workspace) -> CheckResult:
    global _WS
    _WS = ws
    raiz = ws.root

    try:
        arquivos, soma_tab = medir_checklist(raiz)
        tabelas_ddl = medir_ddl(raiz)
        arquivos_plano = medir_plano(raiz)
        paginas = medir_paginas_site(raiz)
        censo, especiais = medir_censo(raiz)
        da_serie, ignoradas = citacoes(raiz)
        declaradas = censo_declarado(raiz)
        req_problemas, req_ok = _checar_requisitos_tabela(raiz)
        rastro_problemas, rastro_ok = _checar_rastreabilidade(raiz)
    except Erro as erro:
        return CheckResult("contagens", False, str(erro))

    problemas: list[str] = []
    if soma_tab != tabelas_ddl:
        problemas.append(
            f"`Tab.` soma {soma_tab}, mas `ddl-confirmado.md` tem {tabelas_ddl} `CREATE TABLE`"
        )
    if arquivos != arquivos_plano:
        problemas.append(
            f"§2 lista {arquivos} arquivos, mas `plano-migrations.md` cita {arquivos_plano}"
        )

    medido = {"tabelas": soma_tab, "arquivos": arquivos, "páginas": paginas, **censo}
    for citacao in da_serie:
        esperado = medido[citacao.unidade]
        if citacao.valor != esperado:
            problemas.append(
                f"{citacao.arquivo}:{citacao.linha}: cita {citacao.valor} "
                f"{citacao.unidade}, medido {esperado}"
            )

    de_paginas: list[str] = []
    for relativo, sistema in _dashboards(raiz):
        achados, oks = _checar_arquivo(
            raiz, relativo, sistema, censo["fontes"], paginas, censo["publicadas"],
            censo["planejamento"],
        )
        problemas += achados
        de_paginas += oks
    achados, oks = _checar_arquivo(
        raiz, STATUS, None, censo["fontes"], paginas, censo["publicadas"],
        censo["planejamento"],
    )
    problemas += achados
    de_paginas += oks
    achados, oks = _checar_inventario_dashboards(raiz)
    problemas += achados
    de_paginas += oks

    censos_ok: list[str] = []
    for citacao in declaradas:
        esperado = censo[citacao.unidade]
        if citacao.valor != esperado:
            problemas.append(
                f"{citacao.arquivo}:{citacao.linha}: censo cita {citacao.valor} "
                f"{citacao.unidade}, medido {esperado}"
            )
        else:
            censos_ok.append(
                f"{citacao.arquivo}:{citacao.linha}: {citacao.valor} {citacao.unidade} no censo"
            )

    resumo = (
        f"{arquivos} arquivos, `Tab.` {soma_tab}, DDL {tabelas_ddl}, "
        f"plano {arquivos_plano}, site {paginas} páginas montadas; "
        f"censo {censo['fontes']} páginas de documentação = {censo['publicadas']} publicadas + "
        f"{censo['planejamento']} de planejamento; "
        f"{censo['aceito']} aceito + {censo['proposto']} proposto + "
        f"{censo['sem linha']} sem linha + {len(especiais)} fora do censo; "
        f"{len(da_serie) + len(declaradas)} citação(ões) da série, {len(ignoradas)} de outro dono, "
        f"{len(de_paginas)} de páginas/fatias"
    )
    detalhes = [f"fora do censo {relativo} ({motivo})" for relativo, motivo in especiais]
    detalhes += [
        f"ignorado {c.arquivo}:{c.linha}: {c.valor} {c.unidade} ({dono})"
        for c, dono in ignoradas
    ]
    detalhes += [f"ok {c.arquivo}:{c.linha}: {c.valor} {c.unidade}" for c in da_serie]
    problemas += req_problemas + rastro_problemas
    detalhes += [f"ok {linha}" for linha in de_paginas + censos_ok + req_ok + rastro_ok]
    if problemas:
        return CheckResult("contagens", False, resumo, problems=problemas, details=detalhes)
    return CheckResult("contagens", True, resumo, details=detalhes)
