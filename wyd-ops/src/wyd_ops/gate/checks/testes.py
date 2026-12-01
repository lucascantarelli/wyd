"""Gate de contagem de testes: mede a suíte e confere o número que a documentação cita.

A medição é **estática** (AST e regex), não um `pytest --collect-only`: coletar a suíte custa ~3 s,
um quarto do `gate fast`, e o gate roda a cada push. A equivalência com o coletor de verdade não fica
na palavra deste módulo — `tests/gate/checks/test_testes.py` roda o coletor real e reprova se os dois
números divergirem, então o caminho rápido não pode envelhecer calado.

Mede:

- **arquivos** e **casos** Python em `wyd-ops/tests/**/test_*.py`: função `test_*` no topo do módulo e
  método `test_*` de classe que o pytest coleta (derivada de `TestCase` ou com nome começando em `Test`);
  o arquivo é citado pelo caminho a partir de `wyd-ops/`, que é a pasta espelhada pelo teste;
- **arquivos** e **casos** Node em `wyd-ops/tests/unitario/*.test.mjs`: `test(` no começo da linha, que
  é a forma que o `node --test` conta.

Cada citação de `CITACOES` é conferida; frase reescrita a ponto de o padrão não casar também reprova,
para a contagem não sair da verificação sem ninguém notar. A quebra por arquivo é de
`plano-de-testes.md`, a dona do número: todo `test_*.py` medido precisa aparecer lá com a contagem certa.
"""

from __future__ import annotations

import ast
import re
from dataclasses import dataclass

from ..model import CheckResult
from ..workspace import Workspace

TESTS = "wyd-ops/tests"
NODE = "wyd-ops/tests/unitario"
PLANO = "planejamento-1.0.0/wyd-ops/docs/planos/plano-de-testes.md"
ESTRATEGIA = "planejamento-1.0.0/wyd-ops/docs/planos/estrategia-de-testes.md"
MAPA = "planejamento-1.0.0/wyd-docs/docs/planos/mapa-de-gaps.md"
PANORAMA = "planejamento-1.0.0/wyd-1.0.0.md"
PROPOSTA = "planejamento-1.0.0/wyd-ops/proposta-migracao-dos-scripts-para-o-cli.md"


@dataclass(frozen=True)
class Citacao:
    """Uma frase que publica número: arquivo, rótulo para a mensagem e grupos na ordem das medidas."""

    arquivo: str
    rotulo: str
    padrao: re.Pattern[str]
    medidas: tuple[str, ...]


CITACOES: tuple[Citacao, ...] = (
    Citacao(
        PLANO,
        "suíte Python (arquivos e casos)",
        re.compile(r"suíte Python tem \*\*(\d+) arquivos\*\* e \*\*(\d+) casos\*\*"),
        ("arquivos_py", "casos_py"),
    ),
    Citacao(
        PLANO,
        "suíte Node (arquivos e casos)",
        re.compile(r"Node tem \*\*(\d+) arquivo\*\* com \*\*(\d+) casos\*\*"),
        ("arquivos_node", "casos_node"),
    ),
    Citacao(
        ESTRATEGIA,
        "suíte Python (arquivos e casos)",
        re.compile(r"\*\*(\d+) arquivos e (\d+) casos Python\*\*"),
        ("arquivos_py", "casos_py"),
    ),
    Citacao(
        ESTRATEGIA,
        "suíte Node (arquivos e casos)",
        re.compile(r"\*\*(\d+) arquivo Node com (\d+) casos\*\*"),
        ("arquivos_node", "casos_node"),
    ),
    Citacao(
        MAPA,
        "suíte Python (arquivos e casos)",
        re.compile(r"(\d+) arquivos de teste Python \((\d+) casos\)"),
        ("arquivos_py", "casos_py"),
    ),
    Citacao(
        MAPA,
        "suíte Node (arquivos e casos)",
        re.compile(r"(\d+) Node \((\d+) casos\)"),
        ("arquivos_node", "casos_node"),
    ),
    Citacao(
        PANORAMA,
        "suíte Python (arquivos e casos)",
        re.compile(r"suíte Python de (\d+) arquivos e (\d+) casos"),
        ("arquivos_py", "casos_py"),
    ),
    Citacao(
        PANORAMA,
        "suíte Node (casos)",
        re.compile(r"(\d+) teste[s]? Node \(`notificacao`, (\d+) casos\)"),
        ("arquivos_node", "casos_node"),
    ),
    Citacao(
        PROPOSTA,
        "Node (casos)",
        re.compile(r"`node --test [^`]+` \| exit \*\*0\*\*, (\d+) testes"),
        ("casos_node",),
    ),
    Citacao(
        PROPOSTA,
        "pytest (casos)",
        re.compile(r"`uv run --project wyd-ops pytest wyd-ops/tests -q` \| exit \*\*0\*\*, (\d+) testes"),
        ("casos_py",),
    ),
)


@dataclass(frozen=True)
class Medida:
    """O que a suíte tem hoje, em arquivos e casos, separada por runner."""

    por_arquivo: dict[str, int]
    arquivos_node: int
    casos_node: int

    @property
    def arquivos_py(self) -> int:
        return len(self.por_arquivo)

    @property
    def casos_py(self) -> int:
        return sum(self.por_arquivo.values())

    def de(self, chave: str) -> int:
        return getattr(self, chave)


def _classe_coletada(no: ast.ClassDef) -> bool:
    """O pytest coleta `TestCase` (qualquer nome) e classe com nome `Test*`."""
    if no.name.startswith("Test"):
        return True
    return any(ast.unparse(base).rsplit(".", 1)[-1] == "TestCase" for base in no.bases)


def _casos_python(codigo: str) -> int:
    total = 0
    for no in ast.parse(codigo).body:
        if isinstance(no, (ast.FunctionDef, ast.AsyncFunctionDef)):
            if no.name.startswith("test_"):
                total += 1
        elif isinstance(no, ast.ClassDef) and _classe_coletada(no):
            total += sum(
                1
                for item in no.body
                if isinstance(item, (ast.FunctionDef, ast.AsyncFunctionDef)) and item.name.startswith("test_")
            )
    return total


def _casos_node(codigo: str) -> int:
    return len(re.findall(r"(?m)^test\(", codigo))


def medir(ws: Workspace) -> Medida:
    """Conta arquivos e casos de cada runner sem importar nem executar a suíte."""
    python = [p for p in sorted((ws.root / TESTS).rglob("test_*.py")) if p.is_file()]
    node = [p for p in sorted((ws.root / NODE).glob("*.test.mjs")) if p.is_file()]
    # A chave é o caminho a partir de `wyd-ops/`, o mesmo que a página dona cita.
    return Medida(
        {p.relative_to(ws.root / "wyd-ops").as_posix(): _casos_python(ws.read(p)) for p in python},
        len(node),
        sum(_casos_node(ws.read(p)) for p in node),
    )


def _linha(texto: str, posicao: int) -> int:
    """Linha da citação, para a mensagem apontar onde o número diverge."""
    return texto.count("\n", 0, posicao) + 1


def quebra_por_arquivo(caminho: str) -> re.Pattern[str]:
    """O padrão da quebra por arquivo — `plano-de-testes.md` é a dona desse número."""
    return re.compile(rf"`{re.escape(caminho)}` \((\d+),")


def _quebra(ws: Workspace, medida: Medida) -> tuple[list[str], int]:
    """A quebra por arquivo é da página dona: nenhum `test_*.py` medido pode faltar lá."""
    caminho = ws.root / PLANO
    if not caminho.is_file():
        return [], 0
    texto = ws.read(caminho)
    problemas: list[str] = []
    conferidas = 0
    for relativo, casos in sorted(medida.por_arquivo.items()):
        achado = quebra_por_arquivo(relativo).search(texto)
        if achado is None:
            problemas.append(f"{PLANO}: não cita `{relativo}` com a contagem")
            continue
        conferidas += 1
        citado = int(achado.group(1))
        if citado != casos:
            problemas.append(
                f"{PLANO}:{_linha(texto, achado.start())}: `{relativo}` cita {citado}, medido {casos}"
            )
    return problemas, conferidas


def run(ws: Workspace) -> CheckResult:
    medida = medir(ws)
    problemas: list[str] = []
    conferidas = 0
    for citacao in CITACOES:
        caminho = ws.root / citacao.arquivo
        if not caminho.is_file():
            problemas.append(f"{citacao.arquivo}: arquivo ausente")
            continue
        texto = ws.read(caminho)
        achados = list(citacao.padrao.finditer(texto))
        if not achados:
            problemas.append(f"{citacao.arquivo}: não encontrei a citação de {citacao.rotulo}")
            continue
        for achado in achados:
            conferidas += 1
            linha = _linha(texto, achado.start())
            for posicao, chave in enumerate(citacao.medidas, start=1):
                citado = int(achado.group(posicao))
                medido = medida.de(chave)
                if citado != medido:
                    problemas.append(
                        f"{citacao.arquivo}:{linha}: {citacao.rotulo} cita {citado}, medido {medido}"
                    )
    da_quebra, conferidas_quebra = _quebra(ws, medida)
    problemas += da_quebra
    resumo = (
        f"{medida.arquivos_py} arquivo(s) e {medida.casos_py} caso(s) Python; "
        f"{medida.arquivos_node} arquivo(s) e {medida.casos_node} caso(s) Node; "
        f"{conferidas + conferidas_quebra} citação(ões) conferida(s)"
    )
    if problemas:
        return CheckResult("testes", False, resumo, problems=problemas)
    return CheckResult("testes", True, resumo)
