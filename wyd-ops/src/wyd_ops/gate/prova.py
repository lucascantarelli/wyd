"""Prova de fogo do domínio `testes`: perturba cada citação e exige que ele reprove.

O `gate check testes` confere citações; este módulo prova que ele **reprova** quando uma delas
diverge — é o `make prova-testes` e o passo `Prova do domínio testes` do job `scripts` do `ci.yml`.
Não é um domínio: não entra no `gate fast` e não olha nada além do que o domínio já olha.

Nenhum número é digitado aqui. Cada caso sai de `testes.CITACOES` — o mesmo dono que o check usa —
e de `testes.quebra_por_arquivo`: o citado é o que o documento já diz, e o medido vem de
`testes.medir`. A perturbação soma **um** ao número, roda o check em processo (sem subprocesso por
caso) e restaura o arquivo byte a byte, conferido por SHA-256.

Exit 0 só quando: a árvore em repouso passa antes de começar, toda perturbação reprova nomeando
arquivo, citado e medido, o caso novo reprova por contagem e por arquivo fora da quebra, e o
arquivo volta ao original em todos os casos.
"""

from __future__ import annotations

import hashlib
from dataclasses import dataclass
from pathlib import Path

from rich.markup import escape

from ..console import erros, saida
from .checks import testes
from .workspace import Workspace

TEMPORARIO = "test_prova_temporario.py"
CONTEUDO_TEMPORARIO = """import unittest


class ProvaTests(unittest.TestCase):
    def test_prova(self):
        pass
"""


@dataclass(frozen=True)
class Perturbacao:
    """Um número real de um documento real, com o intervalo do texto a trocar."""

    arquivo: str
    rotulo: str
    inicio: int
    fim: int
    trocado: str
    citado: int
    medido: int


def _texto(caminho: Path) -> str | None:
    """O texto **cru**, sem tradução de newline: os offsets têm de casar com `_conferir`.

    `read_text` transforma `\r\n` em `\n` e encolhe o índice de cada linha já lida; `_conferir`
    fatia o texto decodificado dos bytes originais. Ler dos dois lados a mesma forma é o que impede
    a prova de perturbar outro trecho em arquivo CRLF — e de restaurar o arquivo com o conteúdo errado.
    """
    return caminho.read_bytes().decode("utf-8") if caminho.is_file() else None


def casos(root: Path, medida: testes.Medida) -> list[Perturbacao]:
    """Uma perturbação por número de cada citação real, mais a quebra por arquivo."""
    perturbacoes: list[Perturbacao] = []
    for citacao in testes.CITACOES:
        texto = _texto(root / citacao.arquivo)
        if texto is None:
            continue
        for achado in citacao.padrao.finditer(texto):
            for posicao, chave in enumerate(citacao.medidas, start=1):
                inicio, fim = achado.span(posicao)
                citado = int(achado.group(posicao))
                documento = Path(citacao.arquivo).name
                perturbacoes.append(
                    Perturbacao(
                        citacao.arquivo,
                        f"{documento} · {citacao.rotulo} · {chave}",
                        inicio,
                        fim,
                        str(citado + 1),
                        citado + 1,
                        medida.de(chave),
                    )
                )
    texto = _texto(root / testes.PLANO)
    if texto is not None:
        for nome, medido in sorted(medida.por_arquivo.items()):
            achado = testes.quebra_por_arquivo(nome).search(texto)
            if achado is None:
                continue
            inicio, fim = achado.span(1)
            citado = int(achado.group(1))
            perturbacoes.append(
                Perturbacao(
                    testes.PLANO,
                    f"{Path(testes.PLANO).name} · quebra por arquivo · {nome}",
                    inicio,
                    fim,
                    str(citado + 1),
                    citado + 1,
                    medido,
                )
            )
    return perturbacoes


def _conferir(root: Path, caso: Perturbacao) -> list[str]:
    """Perturba um número, exige reprovação e devolve o arquivo ao original."""
    caminho = root / caso.arquivo
    original = caminho.read_bytes()
    marca = hashlib.sha256(original).hexdigest()
    texto = original.decode("utf-8")
    novo = texto[: caso.inicio] + caso.trocado + texto[caso.fim :]
    if novo == texto:
        return [f"{caso.rotulo}: a perturbação não alterou o texto"]

    caminho.write_bytes(novo.encode("utf-8"))
    try:
        resultado = testes.run(Workspace(root))
    finally:
        caminho.write_bytes(original)

    problemas: list[str] = []
    if hashlib.sha256(caminho.read_bytes()).hexdigest() != marca:
        problemas.append(f"{caso.rotulo}: {caso.arquivo} não voltou ao original")
    mensagem = " ".join(" ".join(resultado.problems).split())
    esperado = f"cita {caso.citado}, medido {caso.medido}"
    if resultado.ok:
        problemas.append(f"{caso.rotulo}: o domínio passou com {caso.arquivo} citando {esperado}")
    elif caso.arquivo not in mensagem:
        problemas.append(f"{caso.rotulo}: a mensagem não nomeia {caso.arquivo}")
    elif esperado not in mensagem:
        problemas.append(f"{caso.rotulo}: a mensagem não traz '{esperado}'")
    return problemas


def _caso_novo(root: Path, medida: testes.Medida) -> list[str]:
    """Um teste a mais tem de reprovar por contagem e por arquivo fora da quebra."""
    pasta = root / testes.TESTS
    if not pasta.is_dir():
        return ["caso novo: sem `wyd-ops/tests/` para criar o teste temporário"]
    temporario = pasta / TEMPORARIO
    if temporario.exists():
        return [f"caso novo: `tests/{TEMPORARIO}` já existe; apague para rodar a prova"]

    temporario.write_text(CONTEUDO_TEMPORARIO, encoding="utf-8", newline="\n")
    try:
        resultado = testes.run(Workspace(root))
    finally:
        temporario.unlink()

    problemas: list[str] = []
    if resultado.ok:
        return ["caso novo: o domínio passou com um teste a mais na suíte"]
    mensagem = " ".join(" ".join(resultado.problems).split())
    for esperado in (
        f"cita {medida.casos_py}, medido {medida.casos_py + 1}",
        f"não cita `tests/{TEMPORARIO}` com a contagem",
    ):
        if esperado not in mensagem:
            problemas.append(f"caso novo: a mensagem não traz '{esperado}'")
    return problemas


def executar(root: Path) -> int:
    """Roda a prova inteira e devolve o número de falhas encontradas."""
    raiz = Path(root).resolve()
    em_repouso = testes.run(Workspace(raiz))
    if not em_repouso.ok:
        erros.print("[falha]❌  a árvore não passa antes da prova; conserte o gate primeiro[/]")
        for problema in em_repouso.problems:
            erros.print(f"   - {escape(problema)}")
        return max(len(em_repouso.problems), 1)

    medida = testes.medir(Workspace(raiz))
    perturbacoes = casos(raiz, medida)
    saida.print(
        f"[titulo]🧪 prova do domínio `testes`[/] — {len(perturbacoes)} perturbação(ões) "
        f"em {len({caso.arquivo for caso in perturbacoes})} documento(s) e 1 caso novo"
    )

    falhas: list[str] = []
    for caso in perturbacoes:
        problemas = _conferir(raiz, caso)
        falhas += problemas
        marca = "❌" if problemas else "✅"
        saida.print(f"   {marca} {escape(caso.rotulo)} — cita {caso.citado}, medido {caso.medido}")
    novas = _caso_novo(raiz, medida)
    falhas += novas
    saida.print(f"   {'❌' if novas else '✅'} caso novo em `tests/{TEMPORARIO}`")

    for problema in falhas:
        erros.print(f"   [falha]- {escape(problema)}[/]")
    return len(falhas)
