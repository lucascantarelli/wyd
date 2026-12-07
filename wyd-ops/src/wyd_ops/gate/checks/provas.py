"""Gate das provas por item: cada linha da tabela de prova é um contrato verificável.

As skills de revisão e de escrita declaram, por critério, a **norma dona** (arquivo e âncora) e a
**prova** (comando, artefato ou teste). Sem conferência, a tabela vira prosa: âncora renomeada,
comando que não existe e caminho movido passam sem ninguém notar.

Mede, para cada tabela marcada com `<!-- prova-por-item: <eixo> -->`:

1. **o eixo tem dono** — o marcador só pode aparecer na skill dona daquele eixo, e todo eixo
   consolidado precisa de pelo menos uma tabela. Eixo sem tabela fica sem prova; tabela em skill
   que não é dona duplica o critério em dois lugares. Tabela de prova sem marcador também reprova:
   sem marcador ela não pertence a eixo nenhum.
2. **a norma dona existe** — todo caminho em crase na coluna `Norma dona` resolve no disco.
3. **a âncora resolve exatamente** — cada `§` citado precisa ser o número do título (`5.1`) ou o
   título inteiro (`Cabeçalho de página`), sem acento e sem caixa. Prefixo e substring não contam:
   `§Cabeçalho` não resolve `Cabeçalho de página`.
4. **a prova é executável** — a coluna `Prova` tem pelo menos uma referência real: caminho que
   existe, alvo do `Makefile`, subcomando `cargo` conhecido, `git`/`gh`/`docker`/`uv` com o
   subcomando do contrato, `pytest`/`node --test`/`npm run` com alvo existente, `ruff` ou
   `actionlint`. Placeholder (`<crate>`, `<n>`, `...`) não conta, e todo token é conferido — não
   basta o primeiro.
5. **a lacuna é declarada** — `LAC-SKILL-*` citado na prova precisa existir na tabela de lacunas
   de `reorganizacao-de-skills.md` §7.6. Lacuna inventada é regra disfarçada.

Falha (exit 1) listando `arquivo:linha: motivo`; exit 2 quando a árvore de skills não existe.

Uso:
    uv run --project wyd-ops wyd-ops gate check provas --root .
"""

from __future__ import annotations

import json
import re
import unicodedata
from dataclasses import dataclass
from pathlib import Path

from ..model import CheckResult
from ..workspace import Workspace

PASTA_SKILLS = ".agents/skills"
AUDITORIA = "planejamento-0.1.0/wyd-ops/docs/planos/reorganizacao-de-skills.md"
SECAO_LACUNAS = "### 7.6"
MARCADOR = re.compile(r"<!--\s*prova-por-item:\s*([a-z0-9-]+)\s*-->")
CABECALHO = re.compile(r"^\|\s*Critério\s*\|\s*Norma dona\s*\|\s*Prova\s*\|$", re.IGNORECASE)
LINHA_TABELA = re.compile(r"^\s*\|")
SEPARADOR = re.compile(r"^\s*\|(?:\s*:?-+:?\s*\|)+\s*$")
CRASE = re.compile(r"`([^`\n]+)`")
ANCORA = re.compile(r"§\s*([^|;\n]+)")
LAC = re.compile(r"^LAC-SKILL-\d{2}$")
DECLARACAO_LAC = re.compile(r"^\|\s*`(LAC-SKILL-\d{2})`\s*\|", re.M)
TITULO = re.compile(r"^(#{1,6})\s+(.+?)\s*$", re.MULTILINE)
NUMERO = re.compile(r"^(\d+(?:\.\d+)*)\.?\s+(.+)$")
PLACEHOLDER = re.compile(r"[<>*{}]|\.\.\.|N{3,}")
PLACEHOLDER_CMD = re.compile(r"<[^>]+>|\.\.\.")
CARGO = {"build", "check", "clippy", "test", "fmt", "tree", "audit", "deny", "doc", "metadata", "nextest"}
GIT = {"branch", "diff", "grep", "log", "rev-parse", "show", "status"}
GH = {
    ("issue", "list"),
    ("issue", "view"),
    ("pr", "checks"),
    ("pr", "diff"),
    ("pr", "view"),
    ("run", "list"),
    ("run", "view"),
}
RUFF = {"check", "format"}
COMANDOS = {"make", "cargo", "pytest", "uv", "node", "npm", "docker", "git", "gh", "ruff", "actionlint"}

# Manifesto das lacunas. `LACUNAS_ABERTAS` é o conjunto que a auditoria §7.6 precisa declarar e que
# alguma linha de prova precisa citar; `LACUNAS_FECHADAS` guarda a substituição: o id some da
# auditoria, some das citações e o critério nomeado precisa continuar existindo como linha de prova.
# Mudar qualquer um dos dois é decisão do dono, não efeito de renomear texto.
LACUNAS_ABERTAS: frozenset[str] = frozenset({"LAC-SKILL-02", "LAC-SKILL-04", "LAC-SKILL-05"})
LACUNAS_FECHADAS: dict[str, str] = {
    "LAC-SKILL-01": "complexidade e ramos",
    "LAC-SKILL-03": "sinal e dono",
}

# Eixo → skills que podem declarar a tabela. A revisão aponta para o eixo dono; não copia a tabela.
EIXOS: dict[str, frozenset[str]] = {
    "qualidade-design": frozenset({"revisar-codigo"}),
    "seguranca": frozenset({"revisar-codigo"}),
    "performance-dependencias": frozenset({"revisar-codigo"}),
    "codigo-rust": frozenset({"escrever-codigo-rust"}),
    "codigo-python": frozenset({"escrever-codigo-python"}),
    "codigo-nextjs": frozenset({"escrever-codigo-nextjs"}),
    "testes": frozenset({"escrever-testes"}),
    "documentacao": frozenset({"revisar-documentacao"}),
    "devops": frozenset({"revisar-infra", "escrever-infra"}),
    "arquitetura": frozenset({"projetar-arquitetura"}),
    "convencoes": frozenset({"revisar-entrega"}),
    "requisitos": frozenset({"revisar-entrega"}),
    "execucao-issue": frozenset({"executar-issue"}),
}


@dataclass(frozen=True)
class Linha:
    arquivo: str
    numero: int
    criterio: str
    norma: str
    prova: str


def _normalizar(texto: str) -> str:
    sem_acento = "".join(c for c in unicodedata.normalize("NFKD", texto) if not unicodedata.combining(c))
    return re.sub(r"\s+", " ", sem_acento).strip().casefold()


def _titulos(texto: str) -> list[tuple[str, str]]:
    """Formas comparáveis de cada título: (`5.1 política...`, `política...`, `5.1`)."""
    formas: list[tuple[str, str]] = []
    for achado in TITULO.finditer(texto):
        bruto = achado.group(2)
        limpo = bruto.replace("`", "").replace("**", "").strip()
        numero = NUMERO.match(limpo)
        if numero:
            completo = _normalizar(f"{numero.group(1)} {numero.group(2)}")
            titulo = _normalizar(numero.group(2))
            formas.append((completo, titulo))
            formas.append((_normalizar(numero.group(1)), _normalizar(numero.group(1))))
        else:
            formas.append((_normalizar(limpo), _normalizar(limpo)))
    return formas


def _resolve_ancora(ancora: str, formas: list[tuple[str, str]]) -> bool:
    """Só aceita o número do título ou o título inteiro; prefixo e substring ficam de fora."""
    alvo = _normalizar(ancora.strip().strip(".,;:—–-"))
    if not alvo:
        return False
    return any(alvo in (bruto, titulo) for bruto, titulo in formas)


def _ancoras(celula: str) -> list[str]:
    """Âncoras citadas: `§5.1`, `§Cabeçalho de página` ou o título inteiro com parênteses."""
    achados: list[str] = []
    for achado in ANCORA.finditer(celula):
        ancora = achado.group(1).strip().strip("`")
        if ancora:
            achados.append(ancora)
    return achados


def _alvos_make(root: Path) -> set[str]:
    makefile = root / "Makefile"
    if not makefile.is_file():
        return set()
    texto = makefile.read_text(encoding="utf-8")
    return set(re.findall(r"^([A-Za-z0-9_-]+):(?!=)", texto, re.M))


def _scripts_npm(root: Path) -> set[str]:
    pacote = root / "wyd-portal/package.json"
    if not pacote.is_file():
        return set()
    return set(json.loads(pacote.read_text(encoding="utf-8")).get("scripts", {}))


def _existe(root: Path, citado: str) -> bool:
    if PLACEHOLDER.search(citado):
        return False
    alvo = root / citado.split("#", 1)[0]
    return alvo.exists()


def _caminhos_no_comando(comando: str) -> list[str]:
    partes = comando.split()
    return [parte for parte in partes[1:] if not parte.startswith("-") and "/" in parte]


def _motivo_do_comando(root: Path, token: str) -> str | None:
    """Valida o subcomando e os alvos do comando; devolve o motivo da reprovação ou None."""
    partes = token.split()
    primeiro = partes[0]
    if PLACEHOLDER_CMD.search(token):
        return "prova com placeholder, que não é comando real"
    if primeiro == "make":
        alvos = [p for p in partes[1:] if not p.startswith("-")]
        if not alvos:
            return "`make` sem alvo do Makefile"
        for alvo in alvos:
            if alvo not in _alvos_make(root):
                return f"`make {alvo}` não é alvo do Makefile"
    elif primeiro == "cargo":
        if len(partes) < 2 or partes[1] not in CARGO:
            return f"`cargo {partes[1] if len(partes) > 1 else ''}` sem subcomando do contrato"
    elif primeiro == "git":
        if len(partes) < 2 or partes[1] not in GIT:
            return f"`git {partes[1] if len(partes) > 1 else ''}` fora do contrato"
    elif primeiro == "gh":
        if tuple(partes[1:3]) not in GH:
            return f"`gh {' '.join(partes[1:3])}` fora do contrato"
    elif primeiro == "docker":
        if " ".join(partes[:3]) != "docker compose config":
            return "`docker` só entra como `docker compose config`"
    elif primeiro == "uv":
        if "run" not in partes or "--project" not in partes:
            return "`uv` só entra como `uv run --project wyd-ops ...`"
        projeto = partes[partes.index("--project") + 1] if len(partes) > partes.index("--project") + 1 else ""
        if projeto != "wyd-ops":
            return "`uv run --project` aponta para projeto fora de `wyd-ops`"
    elif primeiro == "npm":
        if "run" not in partes or len(partes) <= partes.index("run") + 1:
            return "`npm` sem script"
        script = partes[partes.index("run") + 1]
        if script not in _scripts_npm(root):
            return f"`npm run {script}` não existe em wyd-portal/package.json"
    elif primeiro == "node":
        if "--test" not in partes:
            return "`node` só entra como `node --test <alvo>`"
    elif primeiro == "ruff":
        if len(partes) < 2 or partes[1] not in RUFF:
            return f"`ruff {partes[1] if len(partes) > 1 else ''}` fora do contrato"
    for caminho in _caminhos_no_comando(token):
        if not _existe(root, caminho):
            return f"`{caminho}` não existe no repositório"
    return None


def _prova_valida(root: Path, texto: str, lacunas: set[str]) -> list[str]:
    """Devolve os motivos de a prova não valer; lista vazia quando há referência real."""
    tokens = CRASE.findall(texto)
    if not tokens:
        return ["prova sem referência em `crase`"]
    problemas: list[str] = []
    validos = 0
    for token in tokens:
        if token in lacunas:
            validos += 1
            continue
        if token.startswith("LAC-SKILL-") and token not in lacunas:
            problemas.append(f"`{token}` não está declarada em {AUDITORIA} §7.6")
            continue
        if _existe(root, token):
            validos += 1
            continue
        primeiro = token.split(maxsplit=1)[0] if token.split() else ""
        if primeiro in COMANDOS:
            motivo = _motivo_do_comando(root, token)
            if motivo:
                problemas.append(motivo)
            else:
                validos += 1
        elif "/" in token:
            problemas.append(f"caminho `{token}` não existe no repositório")
    if validos == 0:
        problemas.append("prova sem comando, artefato ou lacuna real")
    return problemas


def _declaradas(root: Path) -> set[str]:
    caminho = root / AUDITORIA
    if not caminho.is_file():
        return set()
    texto = caminho.read_text(encoding="utf-8")
    inicio = texto.find(SECAO_LACUNAS)
    if inicio < 0:
        return set()
    corpo = texto[inicio + len(SECAO_LACUNAS) :]
    fim = re.search(r"^### ", corpo, re.M)
    return set(DECLARACAO_LAC.findall(corpo[: fim.start()] if fim else corpo))


def _linhas(arquivo: str, texto: str) -> tuple[list[tuple[str, Linha]], list[str]]:
    """Lê cada marcador e a tabela seguinte; tabela de prova sem marcador também reprova."""
    tabelas: list[tuple[str, Linha]] = []
    problemas: list[str] = []
    linhas = texto.splitlines()
    for indice, linha in enumerate(linhas):
        marcador = MARCADOR.search(linha)
        if marcador is None:
            continue
        eixo = marcador.group(1)
        cabecalho = None
        for deslocamento in range(indice + 1, min(indice + 4, len(linhas))):
            if LINHA_TABELA.match(linhas[deslocamento]):
                cabecalho = deslocamento
                break
        if cabecalho is None or not CABECALHO.match(linhas[cabecalho].strip()):
            problemas.append(
                f"{arquivo}:{indice + 1}: eixo `{eixo}` sem tabela `| Critério | Norma dona | Prova |`"
            )
            continue
        for posicao in range(cabecalho + 1, len(linhas)):
            atual = linhas[posicao]
            if not LINHA_TABELA.match(atual):
                break
            if SEPARADOR.match(atual):
                continue
            celulas = [celula.strip() for celula in atual.strip().strip("|").split("|")]
            if len(celulas) != 3:
                problemas.append(
                    f"{arquivo}:{posicao + 1}: linha da tabela `{eixo}` com {len(celulas)} coluna(s); "
                    "o contrato exige Critério, Norma dona e Prova"
                )
                continue
            criterio, norma, prova = celulas
            if not criterio or not norma or not prova:
                problemas.append(f"{arquivo}:{posicao + 1}: linha da tabela `{eixo}` com célula vazia")
                continue
            tabelas.append((eixo, Linha(arquivo, posicao + 1, criterio, norma, prova)))
    for indice, linha in enumerate(linhas):
        if not CABECALHO.match(linha.strip()):
            continue
        if any(MARCADOR.search(linhas[j]) for j in range(max(0, indice - 3), indice)):
            continue
        problemas.append(
            f"{arquivo}:{indice + 1}: tabela `| Critério | Norma dona | Prova |` sem marcador "
            "`<!-- prova-por-item: <eixo> -->`; tabela sem eixo não tem dono"
        )
    return tabelas, problemas


def _checar_tabela(
    ws: Workspace, linha: Linha, lacunas: set[str], cache_titulos: dict[str, list[tuple[str, str]]]
) -> list[str]:
    problemas: list[str] = []
    raiz = ws.root
    tokens = CRASE.findall(linha.norma)
    caminhos = [token for token in tokens if "/" in token or token.endswith(".md")]
    if not caminhos:
        problemas.append(
            f"{linha.arquivo}:{linha.numero}: norma dona sem caminho de página em `crase` "
            f"(critério `{linha.criterio}`)"
        )
        return problemas
    existentes: list[Path] = []
    for caminho in caminhos:
        if not _existe(raiz, caminho):
            problemas.append(
                f"{linha.arquivo}:{linha.numero}: norma dona `{caminho}` não existe "
                f"(critério `{linha.criterio}`)"
            )
            continue
        existentes.append(raiz / caminho)
    ancoras = _ancoras(linha.norma)
    if not ancoras:
        problemas.append(
            f"{linha.arquivo}:{linha.numero}: norma dona sem âncora `§` (critério `{linha.criterio}`)"
        )
    for ancora in ancoras:
        resolvida = False
        for caminho in existentes:
            chave = ws.relative(caminho)
            if chave not in cache_titulos:
                cache_titulos[chave] = _titulos(ws.read(caminho))
            if _resolve_ancora(ancora, cache_titulos[chave]):
                resolvida = True
                break
        if not resolvida:
            problemas.append(
                f"{linha.arquivo}:{linha.numero}: âncora `§{ancora}` não resolve em "
                f"{', '.join(f'`{ws.relative(c)}`' for c in existentes)} (critério `{linha.criterio}`)"
            )
    problemas += [
        f"{linha.arquivo}:{linha.numero}: {motivo} (critério `{linha.criterio}`)"
        for motivo in _prova_valida(raiz, linha.prova, lacunas)
    ]
    return problemas


def _manifesto(declaradas: set[str], linhas: list[Linha]) -> list[str]:
    """Trava o conjunto de lacunas nas duas direções e exige a prova que substitui a fechada."""
    problemas: list[str] = []
    citadas = {
        token for linha in linhas for token in CRASE.findall(linha.prova) if token.startswith("LAC-SKILL-")
    }
    for nova in sorted(declaradas - LACUNAS_ABERTAS):
        problemas.append(
            f"{AUDITORIA} §7.6: `{nova}` declarada sem manifesto; lacuna nova exige decisão e prova, "
            "não só uma linha na tabela"
        )
    for sumida in sorted(LACUNAS_ABERTAS - declaradas):
        problemas.append(f"{AUDITORIA} §7.6: `{sumida}` desapareceu do manifesto sem prova que a substitua")
    for aberta in sorted(LACUNAS_ABERTAS):
        if aberta not in citadas:
            problemas.append(f"{AUDITORIA} §7.6: `{aberta}` está declarada e nenhuma linha de prova a cita")
    for fechada, criterio in sorted(LACUNAS_FECHADAS.items()):
        if fechada in declaradas:
            problemas.append(f"{AUDITORIA} §7.6: `{fechada}` está marcada como fechada e continua declarada")
        if fechada in citadas:
            problemas.append(f"{AUDITORIA} §7.6: `{fechada}` está fechada e ainda é citada como prova")
        if not any(criterio in linha.criterio for linha in linhas):
            problemas.append(
                f"{AUDITORIA} §7.6: `{fechada}` está fechada sem a linha de prova "
                f"`{criterio}` que a substitua"
            )
    return problemas


def run(ws: Workspace) -> CheckResult:
    raiz = ws.root
    pasta = raiz / PASTA_SKILLS
    if not ws.is_dir(pasta):
        return CheckResult("provas", False, f"não encontrei {PASTA_SKILLS}/ em {raiz}")

    textos: dict[str, str] = {}
    problemas: list[str] = []
    linhas: list[tuple[str, Linha]] = []
    for arquivo in sorted(ws.files(pasta, "SKILL.md")):
        rel = ws.relative(arquivo)
        texto = ws.read(arquivo)
        textos[rel] = texto
        encontradas, falhas = _linhas(rel, texto)
        linhas += encontradas
        problemas += falhas
    for arquivo in sorted(ws.files(pasta, "*.md")):
        rel = ws.relative(arquivo)
        if rel in textos or arquivo.name == "README.md":
            continue
        encontradas, falhas = _linhas(rel, ws.read(arquivo))
        linhas += encontradas
        problemas += falhas

    lacunas = _declaradas(raiz)
    cache: dict[str, list[tuple[str, str]]] = {}
    for _, linha in linhas:
        problemas += _checar_tabela(ws, linha, lacunas, cache)
    problemas += _manifesto(lacunas, [linha for _, linha in linhas])

    donos: dict[str, set[str]] = {}
    for arquivo, texto in textos.items():
        skill = Path(arquivo).parent.name
        for eixo in MARCADOR.findall(texto):
            donos.setdefault(eixo, set()).add(skill)
    for eixo in sorted(set(donos) - set(EIXOS)):
        problemas.append(f"{PASTA_SKILLS}:1: eixo `{eixo}` sem dono declarado no contrato")
    for eixo, skills in sorted(donos.items()):
        permitidas = EIXOS.get(eixo)
        if permitidas is None:
            continue
        fora = sorted(skills - permitidas)
        if fora:
            problemas.append(
                f"{PASTA_SKILLS}:1: eixo `{eixo}` declarado em {', '.join(f'`{s}`' for s in fora)}; "
                f"o dono é {', '.join(f'`{s}`' for s in sorted(permitidas))}"
            )
    faltando = sorted(set(EIXOS) - set(donos))
    if faltando:
        problemas.append(
            f"{PASTA_SKILLS}:1: eixo(s) consolidado(s) sem tabela de prova: "
            f"{', '.join(f'`{e}`' for e in faltando)} (dono: "
            f"{', '.join(f'`{sorted(EIXOS[e])[0]}`' for e in faltando)})"
        )

    resumo = (
        f"{len(linhas)} linha(s) de prova em {len(donos)} eixo(s); "
        f"{len(lacunas)} lacuna(s) `LAC-SKILL` declarada(s), "
        f"{len(LACUNAS_FECHADAS)} fechada(s) com prova"
    )
    if problemas:
        return CheckResult("provas", False, resumo, problems=problemas)
    return CheckResult("provas", True, resumo)
