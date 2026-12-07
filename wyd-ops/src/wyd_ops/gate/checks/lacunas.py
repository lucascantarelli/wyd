"""Pergunta: o placar de lacunas que o gate imprime é o mesmo que as tabelas do ledger declaram,
e cada lacuna fechada cita um artefato que existe **e trata do item**?

Três medidas na mesma passada:

1. **Placar.** Lê `planejamento-0.1.0/*/lacunas.md`, conta as linhas da seção dona do registro
   (a seção 2 ou, no `wyd-admin`, a tabela `## Fechadas`), descarta seções de resumo/lista
   (`Situação`, `Resumo`, `Medições herdadas`, `O que não é lacuna`, `Divergências`, `Achados`,
   `Lacunas fechadas`) e deduplica por id entre ledgers — o mesmo id em dois registros é uma
   lacuna, não duas. O estado vem do marcador da linha (`**fechada**`, `(bloqueada)`, …) ou do
   título da seção quando a linha não declara estado (`### LAC-POR-07 — … (fechada)`).
2. **Evidência.** Toda lacuna fechada precisa citar um arquivo que exista e cujo texto mencione um
   termo-âncora da própria lacuna (identificador em `código` da linha) ou a seção `§N` citada.
   Arquivo que existe mas não fala do item não é prova — é ponteiro genérico.
3. **Números publicados.** Número em negrito da linha (`**58 páginas**`, `**34 arquivos**`) precisa
   coincidir com a medição da seção `§N` do arquivo citado: páginas = linhas de tabela com página
   mais os `N páginas` dos títulos das subseções; arquivos, tabelas, fontes e rotas = o número que
   o título da seção declara. Contagem histórica em prosa (sem negrito, com data) não é medida
   vigente e não reprova; o número corrente é o que a linha afirma.

Além disso, confere o placar publicado: toda linha `lacunas medidas: N = F fechadas + B bloqueadas`,
toda fórmula `N = a + p + f + e` fora de trecho histórico (`após`, `estado anterior`, `antes do
briefing`) e as tabelas de lacunas — linha por sistema e linha `**Total**` — têm de bater com a
medição; divergência reprova. Nas tabelas, a coluna `Fechadas` é comparada com as fechadas medidas e
`Abertas + Propostas + Externas` com as bloqueadas.

4. **Bloqueios e decisões dos dashboards/status.** A tabela de bloqueios da §9 e a de decisões
   tomadas da §11 do `status-planejamento.md`, a frase "Não estão fechadas", as contagens
   `N lacunas fecharam`/`N bloqueios`/`Nenhuma lacuna aberta` dos dashboards, o par
   `N decisões tomadas … M continuam abertas` do `wyd-protocol` e a tabela de decisões do
   `wyd-docs` são comparados com o estado do ledger de cada sistema (e com o ledger próprio do
   `wyd-ops`, fora do placar global). Célula de bloqueio exige `bloqueada`; de decisão aprovada,
   `fechada`; contagem de fechadas/bloqueios, o total do ledger. Dashboard sem ledger de decisão
   declara isso no texto (o `wyd-db` o faz na §12).

5. **Citações do censo do `wyd-db`.** O §1 de `wyd-db/lacunas.md` declara o total, as fechadas e as
externas (hoje **39 = 36 fechadas + 3 externas**). A prosa e o atalho são conferidos contra ele:
`as N lacunas`, `N lacunas` em contexto de `wyd-db`, `N lacunas fechadas`/`externas`, `N fechadas` e
`N externas` num placar (`0 abertas … externas`) e `0/0/F/E`. Data anterior à medição na mesma frase
ou seção datada isenta; data em outra frase do bloco não isenta. Recorte que não é censo (sistemas
vizinhos, lacunas de captura, contagem de issues) fica fora.

Uso:
    uv run --project wyd-ops wyd-ops gate check lacunas --root .

Sai com 0 quando placar e evidências fecham, 1 quando algo diverge (imprime `arquivo:linha` e o
motivo) e 2 quando não há registro para medir.
"""

from __future__ import annotations

import re
from pathlib import Path
from typing import NamedTuple

from ..documentacao import PLANEJAMENTO, paginas_publicadas
from ..model import CheckResult
from ..workspace import Workspace
from . import _texto

REGISTRO = "lacunas.md"
_WS: Workspace | None = None


def _ws() -> Workspace:
    if _WS is None:
        raise RuntimeError("lacunas: Workspace não inicializado")
    return _WS


LINHA_LACUNA = re.compile(r"^\| `([A-Z][A-Z0-9]*-[A-Z0-9-]*\d+)`")
LINHA_LACUNA_NEGRITO = re.compile(r"^\| \*\*([A-Z][A-Z0-9-]*\d+)\*\*")
TITULO_LACUNA = re.compile(r"^#{3,4}\s+`?([A-Z][A-Z0-9]*-[A-Z0-9-]*\d+)`?\s*—")
TITULO_SECAO = re.compile(r"^(#{2,4})\s+(.*)")

# O estado é o que a coluna Estado diz; a palavra solta numa justificativa ("a coleta segue
# bloqueada") não reclassifica a lacuna.
FECHADA = re.compile(r"(\*\*fechada|\|\s*fechada\s*\||\(fechada\)|fechada \(|fechada em |fechada;|fechada,)")
BLOQUEADA = re.compile(r"(\*\*bloqueada|\|\s*bloqueada\s*\||\(bloqueada\)|bloqueada como|bloqueada —)")
FECHADA_TEXTO = re.compile(r"(?<!não )(?<!nao )fechad", re.IGNORECASE)
BLOQUEADA_TEXTO = re.compile(r"bloquead", re.IGNORECASE)

SECAO_RESUMO = re.compile(
    r"^(situa[çc][ãa]o|resumo|medi[çc][õo]es herdadas|o que n[ãa]o [ée] lacuna|diverg[êe]ncias|"
    r"achados|o que depende|como uma lacuna fecha|como ler|regra de manuten[çc][ãa]o|"
    r"o que fazer|prazos|donos|estados|marcos|baseline)",
    re.IGNORECASE,
)
SECAO_FECHADAS = re.compile(r"lacunas? fechadas?", re.IGNORECASE)
NUMERACAO = re.compile(r"^\d+(?:\.\d+)*\.?\s*")

ARTEFATO = re.compile(r"`([^`\s]*\.(?:md|rs|sql|py|yml|yaml|toml|json|tsv|sh|html|css|js))(?::\d+)?`")
PERGUNTA = re.compile(r"`(Q-[A-Z]+-\d+|WYDDB-\d{3})`")
ANCORA = re.compile(r"`([A-Za-z_][A-Za-z0-9_.:#$/<>{}\[\]-]{3,})`")
NUMERO_CODIGO = re.compile(r"^[\d.]+$")
PLACAR_CITADO = re.compile(r"lacunas medidas:\s*(\d+)\s*=\s*(\d+)\s*fechadas?\s*\+\s*(\d+)\s*bloqueadas?")
STATUS = "planejamento-0.1.0/status-planejamento.md"
# Células da tabela "Lacunas abertas" do status: `N (M fechadas)`, `N bloqueadas`, `N captura`…
ABERTAS_PAREN = re.compile(r"^(\d+)\s*\((\d+)\s*fechadas?\)$")
ABERTAS_NUM = re.compile(r"^(\d+)(?:\s+(?:bloqueadas?|captura|medição|decisão)(?:\s*\(.*\))?)?$")
OPS_FRASE = re.compile(r"(\d+)\s+fechadas?,\s*(\d+)\s+bloqueada")
ID_CODIGO = re.compile(r"`([A-Z][A-Z0-9]*-[A-Z0-9-]*\d+(?:\.\d+)?)`")
OPS_ID = re.compile(r"`(OPS-\d{2}(?:\.\d+)?)`")
NUMERO_PALAVRA = {
    "duas": 2,
    "dois": 2,
    "tres": 3,
    "três": 3,
    "quatro": 4,
    "cinco": 5,
    "seis": 6,
    "sete": 7,
    "oito": 8,
    "nove": 9,
    "dez": 10,
}
FECHARAM = re.compile(r"(\w+)\s+lacunas?\s+fecharam", re.IGNORECASE)
BLOQUEIOS = re.compile(r"(\w+)\s+bloqueios", re.IGNORECASE)
NENHUM_ABERTO = re.compile(
    r"(?:nenhum[a]?\s+(?:lacuna[s]?|pergunta[s]?)\s+(?:aberta[s]?|em aberto)|"
    r"nenhuma pergunta segue aberta|\*\*Nenhum\.\*\*)",
    re.IGNORECASE,
)
PROTOCOLO_CONTAGEM = re.compile(
    r"(\d+)\s+decisões foram tomadas[\s\S]{0,160}?(\d+)\s+continuam abertas", re.IGNORECASE
)
APROVADA = re.compile(r"aprovad|formalizad|fechad", re.IGNORECASE)
ADIADA = re.compile(r"adiad|bloquead", re.IGNORECASE)

# Somas publicadas em tabela/formula alem da linha canonica. Cada conta e conferida contra a
# medicao: total, fechadas e o bloco das nao fechadas (abertas + propostas + externas).
TABELA_TOTAL = re.compile(
    r"^\|\s*\*\*Total\*\*\s*\|\s*\*\*(\d+)\*\*\s*\|\s*\*\*(\d+)\*\*\s*\|"
    r"\s*\*\*(\d+)\*\*\s*\|\s*\*\*(\d+)\*\*\s*\|\s*\*\*(\d+)\*\*"
)
TABELA_SISTEMA = re.compile(
    r"^\|\s*`(wyd-[a-z]+)`\s*\|\s*(\d+)\s*\|\s*(\d+)\s*\|\s*(\d+)\s*\|"
    r"\s*(\d+)\s*\|\s*(\d+)\s*\|"
)
SOMA_QUATRO = re.compile(r"(\d+)\s*=\s*(\d+)\s*\+\s*(\d+)\s*\+\s*(\d+)\s*\+\s*(\d+)")
PALAVRAS_SOMA = re.compile(
    r"\b(abertas?|abertos?|propostas?|proposta|fechadas?|fechada|externas?|externa)\b",
    re.IGNORECASE,
)
HISTORICO_SOMA = re.compile(r"\bap[oó]s\b|estado anterior|antes do briefing|naquela", re.IGNORECASE)


def _existe(root: Path, indice: dict[str, Path], citado: str) -> Path | None:
    return _ws().find(citado)


def _estado(texto: str, secao: str) -> str | None:
    if FECHADA.search(texto):
        return "fechada"
    if BLOQUEADA.search(texto):
        return "bloqueada"
    if SECAO_FECHADAS.search(secao):
        return "fechada"
    if re.match(r"^fechadas\b", NUMERACAO.sub("", secao), re.IGNORECASE):
        return "fechada"
    if BLOQUEADA_TEXTO.search(texto) and not FECHADA_TEXTO.search(texto):
        return "bloqueada"
    if FECHADA_TEXTO.search(texto):
        return "fechada"
    return None


def _ancoras(texto: str) -> list[str]:
    achados: list[str] = []
    for bruto in ANCORA.findall(texto):
        if "/" in bruto or bruto.endswith((".md", ".rs", ".sql", ".py", ".yml", ".toml", ".json")):
            continue
        if NUMERO_CODIGO.match(bruto) or bruto.startswith("planejamento"):
            continue
        achados.append(bruto)
    return achados


def _corpo_por_numero(texto: str, numero: str) -> str:
    linhas = texto.splitlines()
    for indice, linha in enumerate(linhas):
        achado = re.match(rf"^(#{{1,6}})\s*{re.escape(numero)}\b", linha)
        if not achado:
            continue
        nivel = len(achado.group(1))
        corpo = [linha]
        for seguinte in linhas[indice + 1 :]:
            titulo = re.match(r"^(#{1,6})\s", seguinte)
            if titulo and len(titulo.group(1)) <= nivel:
                break
            corpo.append(seguinte)
        return "\n".join(corpo)
    return ""


def _corpo_por_titulo(texto: str, titulo: str) -> str:
    linhas = texto.splitlines()
    for indice, linha in enumerate(linhas):
        achado = re.match(r"^(#{1,6})\s+(.*)", linha)
        if not achado or titulo.lower() not in achado.group(2).lower():
            continue
        nivel = len(achado.group(1))
        corpo = [linha]
        for seguinte in linhas[indice + 1 :]:
            outro = re.match(r"^(#{1,6})\s", seguinte)
            if outro and len(outro.group(1)) <= nivel:
                break
            corpo.append(seguinte)
        return "\n".join(corpo)
    return ""


DECISAO = re.compile(
    r"(decid|decis|fechad|fecham|aprovad|vigente|regra:|exige|impede|garante|obriga)", re.IGNORECASE
)
IMPLEMENTACAO = (".sql", ".rs", ".js", ".py", ".toml", ".yml", ".yaml")


def _registra_decisao(conteudo: str, ancoras: list[str]) -> bool:
    """O termo-âncora aparece num trecho que enuncia decisão, não numa menção de passagem."""
    for ancora in ancoras:
        for achado in re.finditer(re.escape(ancora), conteudo, re.IGNORECASE):
            janela = conteudo[max(0, achado.start() - 500) : achado.end() + 500]
            if DECISAO.search(janela):
                return True
    return False


UNIDADES = {
    "página": "paginas",
    "páginas": "paginas",
    "arquivo": "arquivos",
    "arquivos": "arquivos",
    "tabela": "tabelas",
    "tabelas": "tabelas",
    "fonte": "fontes",
    "fontes": "fontes",
    "rota": "rotas",
    "rotas": "rotas",
}
NEGRITO = re.compile(r"\*\*(.+?)\*\*", re.DOTALL)
CLAIM = re.compile(r"(\d+)\s*(páginas?|arquivos?|tabelas?|fontes?|rotas?)\b", re.IGNORECASE)


def _claims(texto: str) -> list[tuple[int, str, str]]:
    """Números publicados em negrito: só o que está afirmado como estado, não história em prosa."""
    achados: list[tuple[int, str, str]] = []
    for trecho in NEGRITO.findall(texto):
        for numero, unidade in CLAIM.findall(trecho):
            achados.append((int(numero), UNIDADES[unidade.lower()], f"{numero} {unidade}"))
    return achados


def _medicoes_da_secao(corpo: str) -> dict[str, int]:
    """Mede o que a própria seção declara: páginas listadas e números do título."""
    medidas: dict[str, int] = {}
    paginas = len(re.findall(r"^\|\s*`[^`]+\.md`", corpo, re.MULTILINE))
    for achado in re.finditer(r"^#{3,6}.*?(\d+)\s+páginas?\b", corpo, re.MULTILINE):
        paginas += int(achado.group(1))
    if paginas:
        medidas["paginas"] = paginas
    cabecalho = "\n".join(re.findall(r"^#{2,6}\s+.*$", corpo, re.MULTILINE))
    for achado in re.finditer(r"(\d+)\s+(arquivos?|tabelas?|fontes?|rotas?)\b", cabecalho):
        medidas.setdefault(UNIDADES[achado.group(2).lower()], int(achado.group(1)))
    return medidas


def _confere_numeros(root: Path, indice: dict[str, Path], texto_linha: str, lacuna: str) -> str:
    """Número publicado na linha fechada precisa coincidir com a medição da seção citada."""
    declarados = _claims(texto_linha)
    if not declarados:
        return ""
    if "Refletida em" in texto_linha:
        texto_linha = texto_linha.split("Refletida em", 1)[1]
    for citado in ARTEFATO.findall(texto_linha):
        caminho = _existe(root, indice, citado)
        if caminho is None:
            continue
        try:
            conteudo = _ws().read(caminho, errors="ignore")
        except OSError:
            continue
        for numero in re.findall(r"§(\d+(?:\.\d+)*)", texto_linha):
            medidas = _medicoes_da_secao(_corpo_por_numero(conteudo, numero))
            for valor, unidade, escrito in declarados:
                if unidade in medidas and valor != medidas[unidade]:
                    return (
                        f"lacuna {lacuna}: número publicado {escrito} diverge da medição "
                        f"{medidas[unidade]} {unidade} em {citado} §{numero}"
                    )
    return ""


def _confere_citacao(
    root: Path, indice: dict[str, Path], texto_linha: str, ancoras: list[str], lacuna: str = ""
) -> tuple[bool, str]:
    # Só o ponteiro declarado conta: menção de passagem antes dele não é registro.
    if "Refletida em" in texto_linha:
        texto_linha = texto_linha.split("Refletida em", 1)[1]
    citados = ARTEFATO.findall(texto_linha)
    if not citados:
        return False, "sem artefato citado"
    lidos: list[tuple[str, str]] = []
    for citado in citados:
        caminho = _existe(root, indice, citado)
        if caminho is None:
            continue
        try:
            lidos.append((citado, _ws().read(caminho, errors="ignore")))
        except OSError:
            continue
    if not lidos:
        return False, "artefato citado não existe"
    titulos = re.findall(r"§\"([^\"]+)\"", texto_linha)
    for citado, conteudo in lidos:
        baixo = conteudo.lower()
        variantes = ancoras + [a.split(".")[-1] for a in ancoras if "." in a]
        if lacuna:
            # O registro cita o próprio id da lacuna quando enuncia a decisão.
            variantes = variantes + [lacuna]
        if any(a.lower() in baixo for a in variantes):
            if Path(citado).suffix in IMPLEMENTACAO or _registra_decisao(conteudo, variantes):
                return True, ""
        for titulo in titulos:
            corpo = _corpo_por_titulo(conteudo, titulo.strip().strip("`"))
            if corpo and _registra_decisao(corpo, variantes):
                return True, ""
        for numero in re.findall(r"§(\d+(?:\.\d+)*)", texto_linha):
            corpo = _corpo_por_numero(conteudo, numero)
            if corpo and _registra_decisao(corpo, variantes):
                return True, ""
    return False, f"citação não trata do item ({', '.join(c for c, _ in lidos)})"


def _conta(por_sistema: dict[str, dict[str, int]], sistema: str, estado: str) -> None:
    linha = por_sistema.setdefault(sistema, {"fechada": 0, "bloqueada": 0})
    linha[estado] = linha.get(estado, 0) + 1


# Citações em prosa do censo do `wyd-db` (39 = 36 fechadas + 3 externas). A tabela `| wyd-db |`
# e a fórmula `N = a + p + f + e` já são conferidas por `_confere_somas`; aqui entram a prosa, o
# atalho `0/0/F/E` e o placar `N: 0 abertas, 0 propostas, F fechadas, E externas`.
CENSO_WYD_DB = re.compile(r"^\|\s*Lacunas\s*\([^)]*\)\s*\|\s*(\d+)\s*\|\s*(\d+)[^|]*\|\s*(\d+)")
TOTAL_AS = re.compile(r"\b(?:as|os)\s+(\d+)\*{0,2}\s+lacunas\b", re.IGNORECASE)
TOTAL_BARE = re.compile(r"(\d+)\*{0,2}\s+lacunas\b", re.IGNORECASE)
TOTAL_EQ = re.compile(r"(\d+)\*{0,2}\s*(?:=|:)\s*0\s+abertas?")
FECHADAS_LACUNAS = re.compile(r"(\d+)\*{0,2}\s+lacunas\s+fechadas?", re.IGNORECASE)
FECHADAS_BARE = re.compile(r"(?<!lacunas )(\d+)\*{0,2}\s+fechadas?\b", re.IGNORECASE)
EXTERNAS_LACUNAS = re.compile(r"(\d+)\*{0,2}\s+lacunas\s+externas?", re.IGNORECASE)
EXTERNAS_AS = re.compile(r"\b(?:as|os)\s+(\d+)\*{0,2}\s+externas?\b", re.IGNORECASE)
EXTERNAS_BARE = re.compile(r"(\d+)\*{0,2}\s+externas?\b", re.IGNORECASE)
SOMA_CURTA = re.compile(r"\b0\s*/\s*0\s*/\s*(\d+)\s*/\s*(\d+)\b")
# As dez formas conferidas na prosa exigem uma destas palavras (ou a barra do atalho
# `0/0/F/E`): linha sem nenhuma delas não tem citação possível. Sem esta poda, página que
# menciona o `wyd-db` pagava dez regexes em cada linha para nada.
LINHA_DE_CENSO = re.compile(r"lacun|fechad|extern|abert|/", re.IGNORECASE)
# Toda forma confere um número: o dígito é procurado pelo motor de regex (C), não por um
# laço `any(c.isdigit())` (Python) sobre cada caractere de 52 mil linhas.
DIGITO = re.compile(r"\d")
MARCADOR_HISTORICO = re.compile(
    r"naquele|naquela|na medição|antes|após|continuaram|continuavam|seguiam|\bera\b",
    re.IGNORECASE,
)
TRANSICAO = re.compile(
    r"→|->|\bde\s+\d+\s+para\s+\d+|\b(?:passou|subiu|caiu|saiu)\s+de\b|\bvai de\b",
    re.IGNORECASE,
)


class Medidas(NamedTuple):
    """Censo do §1 do `lacunas.md` do `wyd-db`, pelo contrato público."""

    total: int
    fechadas: int
    bloqueadas: int
    corte: str | None


def medidas(ws: Workspace) -> Medidas:
    global _WS
    _WS = ws
    return Medidas(*_censo_wyd_db(ws.root))


def _censo_wyd_db(root: Path) -> tuple[int, int, int, str | None]:
    caminho = root / PLANEJAMENTO / "wyd-db" / REGISTRO
    if not caminho.is_file():
        return 0, 0, 0, None
    texto = _ws().read(caminho)
    for linha in texto.splitlines():
        achado = CENSO_WYD_DB.match(linha)
        if achado:
            total, bloqueadas, fechadas = (int(g) for g in achado.groups())
            datas = _texto.DATA_RE.findall(texto)
            return total, fechadas, bloqueadas, max(datas) if datas else None
    return 0, 0, 0, None


def _motivos_historicos(linha: str, inicio: int, data_secao: str | None, corte: str | None) -> list[str]:
    """Explica por que uma citação divergente conta como registro, e não como erro."""
    motivos: list[str] = []
    frase = _texto.frase(linha, inicio)
    transicao = TRANSICAO.search(frase)
    if transicao:
        motivos.append(f"transição (`{transicao.group(0).strip()}`)")
    marca = MARCADOR_HISTORICO.search(frase)
    if marca:
        motivos.append(f"marca de registro (`{marca.group(0).strip()}`)")
    if corte:
        datas = _texto.datas_que_qualificam(linha, inicio)
        if datas and min(datas) < corte:
            motivos.append(f"data na frase ({min(datas)})")
        if data_secao and data_secao < corte:
            motivos.append(f"seção datada herdada ({data_secao})")
    return motivos


def _confere_citacoes_wyd_db(root: Path, problemas: list[str]) -> tuple[int, int]:
    total, fechadas, externas, corte = _censo_wyd_db(root)
    if not total:
        return 0, []
    conferidas = 0
    historicas: list[str] = []

    def avaliar(
        rel: str,
        numero: int,
        linha: str,
        inicio: int,
        valor: int,
        esperado: int,
        rotulo: str,
        data_secao: str | None,
    ) -> None:
        nonlocal conferidas, historicas
        conferidas += 1
        if valor == esperado:
            return
        motivos = _motivos_historicos(linha, inicio, data_secao, corte)
        if motivos:
            historicas.append(f"{rel}:{numero}: {valor} {rotulo} — isenta: {'; '.join(motivos)}")
            return
        problemas.append(f"{rel}:{numero}: cita {valor} {rotulo}; lacunas.md §1 mede {esperado}")

    for caminho in paginas_publicadas(_ws()):
        rel = caminho.relative_to(root).as_posix()
        texto = _ws().read(caminho, errors="ignore")
        # Página que não cita o `wyd-db` não tem linha a conferir: sem esta poda, todo
        # `.md` do planejamento passa por `linhas_logicas` e por dez regexes.
        if "wyd-db" not in texto and "/wyd-db/" not in rel:
            continue
        pilha: list[tuple[int, str | None]] = []
        for numero, linha in _texto.linhas_logicas(texto):
            if linha.startswith("#"):
                nivel = len(linha) - len(linha.lstrip("#"))
                while pilha and pilha[-1][0] >= nivel:
                    pilha.pop()
                achado = _texto.DATA_RE.search(linha)
                pilha.append((nivel, achado.group(1) if achado else None))
                continue
            if "/wyd-db/" not in rel and "wyd-db" not in linha:
                continue
            if not LINHA_DE_CENSO.search(linha) or not DIGITO.search(linha):
                continue
            data_secao = _texto.data_da_secao(pilha)
            for achado in TOTAL_AS.finditer(linha):
                depois = linha[achado.end() : achado.end() + 14]
                if re.match(r"\s*\*{0,2}\s*(?:fechad|extern|abert|somad)", depois):
                    continue
                avaliar(
                    rel,
                    numero,
                    linha,
                    achado.start(),
                    int(achado.group(1)),
                    total,
                    "lacunas",
                    data_secao,
                )
            for achado in TOTAL_BARE.finditer(linha):
                if re.search(
                    r"(?:as|os|das|dos)\s+\*{0,2}$",
                    linha[max(0, achado.start() - 12) : achado.start()],
                ):
                    continue
                if "wyd-db" not in _texto.frase(linha, achado.start()):
                    continue
                depois = linha[achado.end() : achado.end() + 18]
                if re.match(r"\s*\*{0,2}\s*(?:fechad|extern|abert|somad|de\s+captura|\(#)", depois):
                    continue
                valor = int(achado.group(1))
                if valor == 0:
                    continue
                avaliar(rel, numero, linha, achado.start(), valor, total, "lacunas", data_secao)
            for achado in TOTAL_EQ.finditer(linha):
                avaliar(
                    rel,
                    numero,
                    linha,
                    achado.start(),
                    int(achado.group(1)),
                    total,
                    "lacunas",
                    data_secao,
                )
            for achado in FECHADAS_LACUNAS.finditer(linha):
                avaliar(
                    rel,
                    numero,
                    linha,
                    achado.start(),
                    int(achado.group(1)),
                    fechadas,
                    "fechadas",
                    data_secao,
                )
            for achado in SOMA_CURTA.finditer(linha):
                avaliar(
                    rel,
                    numero,
                    linha,
                    achado.start(),
                    int(achado.group(1)),
                    fechadas,
                    "fechadas",
                    data_secao,
                )
                avaliar(
                    rel,
                    numero,
                    linha,
                    achado.start(),
                    int(achado.group(2)),
                    externas,
                    "externas",
                    data_secao,
                )
            for achado in FECHADAS_BARE.finditer(linha):
                contexto = _texto.frase(linha, achado.start())
                if "abertas" in contexto and "externas" in contexto:
                    avaliar(
                        rel,
                        numero,
                        linha,
                        achado.start(),
                        int(achado.group(1)),
                        fechadas,
                        "fechadas",
                        data_secao,
                    )
            for achado in EXTERNAS_AS.finditer(linha):
                avaliar(
                    rel,
                    numero,
                    linha,
                    achado.start(),
                    int(achado.group(1)),
                    externas,
                    "externas",
                    data_secao,
                )
            for achado in EXTERNAS_LACUNAS.finditer(linha):
                avaliar(
                    rel,
                    numero,
                    linha,
                    achado.start(),
                    int(achado.group(1)),
                    externas,
                    "externas",
                    data_secao,
                )
            for achado in EXTERNAS_BARE.finditer(linha):
                contexto = _texto.frase(linha, achado.start())
                if "fechadas" in contexto and "abertas" in contexto:
                    avaliar(
                        rel,
                        numero,
                        linha,
                        achado.start(),
                        int(achado.group(1)),
                        externas,
                        "externas",
                        data_secao,
                    )
    return conferidas, historicas


def _confere_somas(
    root: Path,
    fechadas: int,
    bloqueadas: int,
    por_sistema: dict[str, dict[str, int]],
    problemas: list[str],
) -> None:
    total = fechadas + bloqueadas
    for caminho in paginas_publicadas(_ws()):
        rel = caminho.relative_to(root).as_posix()
        texto = _ws().read(caminho, errors="ignore")
        # As três formas abaixo são tabela (`|`) ou soma (`=`): página sem nenhum dos dois
        # não tem o que conferir, e `splitlines()` de 656 páginas é custo sem retorno.
        if "|" not in texto and "=" not in texto:
            continue
        for numero, linha in enumerate(texto.splitlines(), start=1):
            # Mesma razão, linha a linha: `PALAVRAS_SOMA.sub` e `SOMA_QUATRO` em toda a prosa
            # eram a maior parte da duração do domínio.
            if "|" not in linha and "=" not in linha:
                continue
            achado = TABELA_TOTAL.match(linha)
            if achado:
                t, a, p, f, e = (int(g) for g in achado.groups())
                if (t, f, a + p + e) != (total, fechadas, bloqueadas):
                    problemas.append(
                        f"{rel}:{numero}: soma da tabela {t} = {a} + {p} + {f} + {e} "
                        f"diverge da medicao {total} = {fechadas} fechadas + {bloqueadas} "
                        "nao fechadas"
                    )
                elif t != a + p + f + e:
                    problemas.append(f"{rel}:{numero}: soma da tabela {t} != {a} + {p} + {f} + {e}")
                continue
            achado = TABELA_SISTEMA.match(linha)
            if achado:
                sistema = achado.group(1)
                t, a, p, f, e = (int(g) for g in achado.groups()[1:])
                medida = por_sistema.get(sistema)
                if medida is None:
                    problemas.append(f"{rel}:{numero}: sistema `{sistema}` sem ledger medido")
                    continue
                mf = medida.get("fechada", 0)
                mb = medida.get("bloqueada", 0)
                if (t, f, a + p + e) != (mf + mb, mf, mb):
                    problemas.append(
                        f"{rel}:{numero}: linha de `{sistema}` cita {t} = {a} + {p} + {f} + {e}; "
                        f"medido {mf + mb} = {mf} fechadas + {mb} nao fechadas"
                    )
                elif t != a + p + f + e:
                    problemas.append(f"{rel}:{numero}: linha de `{sistema}`: {t} != {a} + {p} + {f} + {e}")
                continue
            if HISTORICO_SOMA.search(linha):
                continue
            normal = PALAVRAS_SOMA.sub("", linha)
            for achado in SOMA_QUATRO.finditer(normal):
                t, a, p, f, e = (int(g) for g in achado.groups())
                if t != total:
                    continue
                if (f, a + p + e) != (fechadas, bloqueadas):
                    problemas.append(
                        f"{rel}:{numero}: soma citada {t} = {a} + {p} + {f} + {e} diverge da "
                        f"medicao {total} = {fechadas} fechadas + {bloqueadas} nao fechadas"
                    )


def _conta_ops(root: Path) -> dict[str, int]:
    """Placar do ledger do `wyd-ops` (§2), que o placar global deixa fora."""
    caminho = root / PLANEJAMENTO / "wyd-ops/docs/lacunas.md"
    medida = {"fechada": 0, "bloqueada": 0}
    if not _ws().exists(caminho):
        return medida
    secao = ""
    for linha in _ws().read(caminho).splitlines():
        titulo = TITULO_SECAO.match(linha)
        if titulo:
            secao = titulo.group(2).strip()
            continue
        if not re.match(r"^\d+[. ]*lacunas?\b", secao, re.IGNORECASE):
            continue
        achado = LINHA_LACUNA.match(linha) or LINHA_LACUNA_NEGRITO.match(linha)
        if not achado:
            continue
        estado = _estado(linha, secao)
        if estado in medida:
            medida[estado] += 1
    return medida


def _estados_extras(root: Path) -> dict[str, str]:
    """Estados do ledger do `wyd-ops` (§2 e decisões OPS de §4), fora do placar global."""
    caminho = root / PLANEJAMENTO / "wyd-ops/docs/lacunas.md"
    estados: dict[str, str] = {}
    if not _ws().exists(caminho):
        return estados
    for linha in _ws().read(caminho).splitlines():
        if not linha.lstrip().startswith("|"):
            continue
        for identificador in OPS_ID.findall(linha):
            if FECHADA.search(linha):
                estados.setdefault(identificador, "fechada")
            elif BLOQUEADA.search(linha) or ADIADA.search(linha):
                estados.setdefault(identificador, "bloqueada")
    return estados


def _conferir_bloqueios_decisoes(
    root: Path,
    vistas: dict[str, str],
    por_sistema: dict[str, dict[str, int]],
    problemas: list[str],
) -> int:
    """Bloqueios e decisões dos dashboards/status contra os ledgers."""
    estados = dict(vistas)
    estados.update(_estados_extras(root))
    conferidas = 0
    medidas = dict(por_sistema)
    ops = _conta_ops(root)
    medidas["wyd-ops"] = ops
    status = root / STATUS
    if _ws().exists(status):
        texto_status = _ws().read(status)
        for bloco in re.finditer(r"\*\*Não estão fechadas:\*\*(.*?)(?=\n\n)", texto_status, re.DOTALL):
            numero = texto_status[: bloco.start()].count("\n") + 1
            for identificador in ID_CODIGO.findall(bloco.group(1)):
                estado = estados.get(identificador)
                if estado is None:
                    continue
                if estado != "bloqueada":
                    problemas.append(
                        f"{STATUS}:{numero}: {identificador} é citada como não fechada, "
                        f"mas o ledger diz `{estado}`"
                    )
                else:
                    conferidas += 1
        secao = ""
        for numero, linha in enumerate(texto_status.splitlines(), start=1):
            if linha.startswith("## "):
                secao = linha
            if not linha.lstrip().startswith("|"):
                continue
            celulas = [celula.strip() for celula in linha.strip().strip("|").split("|")]
            if not celulas:
                continue
            for identificador in ID_CODIGO.findall(celulas[0]):
                estado = estados.get(identificador)
                if estado is None:
                    continue
                if secao.startswith("## 9") and estado != "bloqueada":
                    problemas.append(
                        f"{STATUS}:{numero}: {identificador} está na tabela de bloqueios, "
                        f"mas o ledger diz `{estado}`"
                    )
                    continue
                if APROVADA.search(linha) and estado != "fechada":
                    problemas.append(
                        f"{STATUS}:{numero}: {identificador} é citada como aprovada, "
                        f"mas o ledger diz `{estado}`"
                    )
                elif ADIADA.search(linha) and estado != "bloqueada":
                    problemas.append(
                        f"{STATUS}:{numero}: {identificador} é citada como adiada/bloqueada, "
                        f"mas o ledger diz `{estado}`"
                    )
                elif "Não estão fechadas" not in linha:
                    conferidas += 1

    for sistema, medida in medidas.items():
        caminho = root / PLANEJAMENTO / sistema / f"{sistema}-0.1.0.md"
        if not _ws().exists(caminho):
            continue
        texto = _ws().read(caminho)
        relativo = caminho.relative_to(root).as_posix()
        for achado in FECHARAM.finditer(texto):
            palavra = achado.group(1).lower()
            citado = NUMERO_PALAVRA.get(palavra)
            if citado is not None and citado != medida["fechada"]:
                problemas.append(
                    f"{relativo}: cita {citado} lacunas fechadas ({palavra}), "
                    f"medido {medida['fechada']} no ledger"
                )
            elif citado is not None:
                conferidas += 1
        for achado in BLOQUEIOS.finditer(texto):
            palavra = achado.group(1).lower()
            citado = NUMERO_PALAVRA.get(palavra)
            if citado is not None and citado != medida["fechada"]:
                problemas.append(
                    f"{relativo}: cita {citado} bloqueios, medido {medida['fechada']} fechadas "
                    "no ledger (bloqueios históricos encerrados)"
                )
            elif citado is not None:
                conferidas += 1
        if NENHUM_ABERTO.search(texto) and medida["bloqueada"] != 0:
            problemas.append(
                f"{relativo}: afirma que nenhuma lacuna/pergunta segue aberta, "
                f"mas o ledger tem {medida['bloqueada']} bloqueadas"
            )
        for achado in PROTOCOLO_CONTAGEM.finditer(texto):
            tomadas, abertas = (int(g) for g in achado.groups())
            if (tomadas, abertas) != (medida["fechada"], medida["bloqueada"]):
                problemas.append(
                    f"{relativo}: cita {tomadas} decisões tomadas e {abertas} abertas, "
                    f"medido {medida['fechada']} fechadas e {medida['bloqueada']} bloqueadas"
                )
            else:
                conferidas += 1
        if sistema == "wyd-docs":
            inicio = texto.find("## 10.")
            fim = texto.find("## 11.", inicio) if inicio >= 0 else -1
            secao = texto[inicio:fim] if inicio >= 0 and fim > inicio else ""
            deslocamento = texto[:inicio].count("\n") if inicio >= 0 else 0
            linhas = [
                (deslocamento + numero, linha)
                for numero, linha in enumerate(secao.splitlines(), start=1)
                if re.match(r"^\|\s*\d+\s*\|", linha) and "LPDOC-" in linha
            ]
            if linhas and len(linhas) != medida["fechada"] + medida["bloqueada"]:
                problemas.append(
                    f"{relativo}: tabela de decisões com {len(linhas)} linhas, "
                    f"ledger com {medida['fechada'] + medida['bloqueada']} lacunas"
                )
            for numero, linha in linhas:
                for identificador in ID_CODIGO.findall(linha):
                    if identificador.startswith("LPDOC-") and estados.get(identificador) != "fechada":
                        problemas.append(
                            f"{relativo}:{numero}: {identificador} na tabela de decisões, "
                            f"ledger `{estados.get(identificador, 'ausente')}`"
                        )
    return conferidas


def _confere_status(root: Path, por_sistema: dict[str, dict[str, int]], problemas: list[str]) -> int:
    """Tabela "Lacunas abertas" e a frase do `wyd-ops` do status contra os ledgers."""
    caminho = root / STATUS
    if not _ws().exists(caminho):
        return 0
    ops = _conta_ops(root)
    conferidas = 0
    for numero, linha in enumerate(_ws().read(caminho).splitlines(), start=1):
        celulas = [celula.strip() for celula in linha.strip().strip("|").split("|")]
        if len(celulas) == 5:
            nome = re.fullmatch(r"`?(wyd-[a-z]+)`?", celulas[0])
            if nome:
                sistema = nome.group(1)
                medida = ops if sistema == "wyd-ops" else por_sistema.get(sistema)
                celula = celulas[-1]
                if medida and not celula.startswith("várias"):
                    achado = ABERTAS_PAREN.fullmatch(celula)
                    if achado:
                        abertas, fechadas = (int(g) for g in achado.groups())
                        if (abertas, fechadas) != (medida["bloqueada"], medida["fechada"]):
                            problemas.append(
                                f"{STATUS}:{numero}: {sistema} cita {abertas} abertas / "
                                f"{fechadas} fechadas, medido {medida['bloqueada']} / "
                                f"{medida['fechada']} no ledger"
                            )
                        else:
                            conferidas += 1
                        continue
                    achado = ABERTAS_NUM.fullmatch(celula)
                    if achado:
                        abertas = int(achado.group(1))
                        if abertas != medida["bloqueada"]:
                            problemas.append(
                                f"{STATUS}:{numero}: {sistema} cita {abertas} abertas, "
                                f"medido {medida['bloqueada']} no ledger"
                            )
                        else:
                            conferidas += 1
        if "wyd-ops/docs/lacunas.md" in linha:
            achado = OPS_FRASE.search(linha)
            if achado:
                fechadas, bloqueadas = (int(g) for g in achado.groups())
                if (fechadas, bloqueadas) != (ops["fechada"], ops["bloqueada"]):
                    problemas.append(
                        f"{STATUS}:{numero}: wyd-ops cita {fechadas} fechadas / "
                        f"{bloqueadas} bloqueadas, medido {ops['fechada']} / "
                        f"{ops['bloqueada']} no ledger"
                    )
                else:
                    conferidas += 1
    return conferidas


def verificar(root: Path) -> tuple[int, int, int, list[str], int, list[str]]:
    base = root / PLANEJAMENTO
    registros = sorted(base.glob(f"*/{REGISTRO}"))
    if not registros:
        raise SystemExit(f"verificar-lacunas: nenhum {PLANEJAMENTO}/*/{REGISTRO} em {root}")

    indice = _ws().index()
    problemas: list[str] = []
    vistas: dict[str, str] = {}
    por_sistema: dict[str, dict[str, int]] = {}

    for registro in registros:
        nome = registro.relative_to(root).as_posix()
        linhas = _ws().read(registro).splitlines()
        secao = ""
        linhas_da_secao: list[int] = []
        for numero, linha in enumerate(linhas, start=1):
            titulo = TITULO_SECAO.match(linha)
            if titulo:
                secao = titulo.group(2).strip()
                continue
            if SECAO_RESUMO.match(NUMERACAO.sub("", secao)):
                continue
            achado = LINHA_LACUNA.match(linha) or LINHA_LACUNA_NEGRITO.match(linha)
            if not achado:
                continue
            linhas_da_secao.append(numero)
            lacuna = achado.group(1)
            if lacuna in vistas:
                continue
            estado = _estado(linha, secao)
            if estado is None:
                continue
            vistas[lacuna] = estado
            _conta(por_sistema, registro.parent.name, estado)
            if estado == "bloqueada":
                continue
            ancoras = _ancoras(linha)
            ok, motivo = _confere_citacao(root, indice, linha, ancoras, lacuna)
            if not ok:
                problemas.append(f"{nome}:{numero}: lacuna {lacuna}: {motivo}")

        # Registro em prosa: a lacuna é uma seção `### \`ID\` — …`, com o estado no título.
        secoes = list(re.finditer(r"^#{3,4}\s+.*$", "\n".join(linhas), re.MULTILINE))
        for achado in re.finditer(
            r"^(#{3,4})\s+`?([A-Z][A-Z0-9]*-[A-Z0-9-]*\d+)`?\s*—(.*)$",
            "\n".join(linhas),
            re.MULTILINE,
        ):
            lacuna = achado.group(2)
            if lacuna in vistas:
                continue
            inicio = achado.end()
            seguinte = next((s.start() for s in secoes if s.start() > achado.start()), len(linhas))
            corpo = "\n".join(linhas)[inicio:seguinte]
            estado = _estado(achado.group(3), "") or _estado(corpo, "")
            if estado is None:
                continue
            vistas[lacuna] = estado
            _conta(por_sistema, registro.parent.name, estado)
            if estado == "bloqueada":
                continue
            numero = "\n".join(linhas)[: achado.start()].count("\n") + 1
            ancoras = _ancoras(achado.group(3) + corpo)
            ok, motivo = _confere_citacao(root, indice, achado.group(3) + corpo, ancoras, lacuna)
            if not ok:
                problemas.append(f"{nome}:{numero}: lacuna {lacuna}: {motivo}")

    fechadas = sum(1 for e in vistas.values() if e == "fechada")
    bloqueadas = sum(1 for e in vistas.values() if e == "bloqueada")

    # Placar publicado: toda citação tem de coincidir com a medição.
    for caminho in paginas_publicadas(_ws()):
        texto = _ws().read(caminho, errors="ignore")
        # O placar é a frase literal `lacunas medidas:`: página sem ela não tem linha a
        # conferir, e a varredura linha a linha de toda página publicada não pagava o custo.
        if "lacunas medidas:" not in texto:
            continue
        for numero, linha in enumerate(texto.splitlines(), start=1):
            for achado in PLACAR_CITADO.finditer(linha):
                total, f, b = (int(g) for g in achado.groups())
                if (total, f, b) != (fechadas + bloqueadas, fechadas, bloqueadas):
                    rel = caminho.relative_to(root).as_posix()
                    problemas.append(
                        f"{rel}:{numero}: placar citado {total} = {f} + {b} diverge da medição "
                        f"{fechadas + bloqueadas} = {fechadas} + {bloqueadas}"
                    )

    # Número publicado no ledger coincide com a medição da seção citada, inclusive nas linhas
    # das seções de divergência, que ficam fora do placar mas publicam contagem.
    for registro in registros:
        nome = registro.relative_to(root).as_posix()
        for numero, linha in enumerate(_ws().read(registro).splitlines(), start=1):
            if "Refletida em" not in linha:
                continue
            achado = LINHA_LACUNA.match(linha) or LINHA_LACUNA_NEGRITO.match(linha)
            divergencia = _confere_numeros(root, indice, linha, achado.group(1) if achado else "")
            if divergencia:
                problemas.append(f"{nome}:{numero}: {divergencia}")
    _confere_somas(root, fechadas, bloqueadas, por_sistema, problemas)
    _confere_status(root, por_sistema, problemas)
    _conferir_bloqueios_decisoes(root, vistas, por_sistema, problemas)
    citacoes, historicas = _confere_citacoes_wyd_db(root, problemas)

    return len(vistas), fechadas, bloqueadas, problemas, citacoes, historicas


def run(ws: Workspace) -> CheckResult:
    global _WS
    _WS = ws
    total, fechadas, bloqueadas, problemas, citacoes, historicas = verificar(ws.root)
    resumo = (
        f"{total} medidas = {fechadas} fechadas + {bloqueadas} bloqueadas; "
        f"{citacoes} citação(ões) do censo do wyd-db conferida(s), {len(historicas)} histórica(s)"
    )
    if problemas:
        return CheckResult("lacunas", False, resumo, problems=problemas, details=historicas)
    return CheckResult("lacunas", True, resumo, details=historicas)
