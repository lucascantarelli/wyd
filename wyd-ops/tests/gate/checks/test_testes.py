"""Testes do domínio `testes` e da prova (`make prova-testes`).

Quatro grupos, cada um preso a um comportamento real do domínio:

- **coleta** — o que o `pytest` coleta de verdade (classe `Test*` sem base, método e função `async`) e o
  que o `node --test` conta (`test(` na coluna zero, só em `tests/unitario/`);
- **citação** — número divergente, quebra por arquivo ausente ou errada, frase repetida conferida em
  todas as ocorrências, frase reescrita que reprova em vez de passar calada e arquivo citado que não
  existe;
- **coletor real** — a contagem estática (a que o `gate fast` usa, porque coletar custa ~3 s) contra o
  `pytest --collect-only`;
- **prova** — o caminho feliz (todas as perturbações reprovam e a árvore volta ao original), os dois
  motivos de recusa de `_caso_novo`, a perturbação que não muda o texto e a conta de `casos()`.

A árvore feliz (`FELIZ`) é a única que satisfaz as dez citações de `testes.CITACOES` e a quebra por
arquivo ao mesmo tempo; sem ela, o caminho em que a prova devolve zero nunca seria exercitado.
"""

from __future__ import annotations

import re
import subprocess
import sys
import unittest
from pathlib import Path
from unittest import mock

from wyd_ops.gate import prova
from wyd_ops.gate.checks import testes
from wyd_ops.gate.model import CheckResult
from wyd_ops.gate.workspace import Workspace

from ..arvore import _repo

MODULO_PY = """import unittest


class UmTests(unittest.TestCase):
    def test_a(self):
        pass

    def test_b(self):
        pass


def test_solta():
    pass


class Ajuda:
    def test_fora(self):
        pass
"""

MODULO_NODE = 'test("a", () => {});\ntest("b", () => {});\n'

PLANO_OK = (
    "# Plano de testes\n\n"
    "**Medido em 2026-11-30 (`V`):** a suíte Python tem **1 arquivos** e **3 casos** — "
    "`tests/test_um.py` (3, uma classe e uma função) —, e o Node tem **1 arquivo** com **2 casos**.\n"
)

ESTRATEGIA_OK = (
    "| `wyd-ops` | `plano-de-testes.md` | **1 arquivos e 3 casos Python** e "
    "**1 arquivo Node com 2 casos**, medidos em 2026-11-30 |\n"
)

MAPA_OK = "| `wyd-ops` | 1 arquivos de teste Python (3 casos) e 1 Node (2 casos) |\n"

PANORAMA_OK = (
    "| `wyd-ops` | suíte Python de 1 arquivos e 3 casos desde 2026-11-30 e "
    "1 teste Node (`notificacao`, 2 casos) |\n"
)

PROPOSTA_OK = (
    "| `node --test wyd-ops/tests/unitario/um.test.mjs` | exit **0**, 2 testes |\n"
    "| `uv run --project wyd-ops pytest wyd-ops/tests -q` | exit **0**, 3 testes |\n"
)

ARVORE = {
    "wyd-ops/tests/test_um.py": MODULO_PY,
    "wyd-ops/tests/unitario/um.test.mjs": MODULO_NODE,
}

#: A única árvore que passa inteira: as dez citações e a quebra por arquivo, todas certas.
FELIZ = {
    **ARVORE,
    testes.PLANO: PLANO_OK,
    testes.ESTRATEGIA: ESTRATEGIA_OK,
    testes.MAPA: MAPA_OK,
    testes.PANORAMA: PANORAMA_OK,
    testes.PROPOSTA: PROPOSTA_OK,
}


class ColetaTests(unittest.TestCase):
    def test_conta_so_o_que_o_pytest_coleta(self) -> None:
        medida = testes.medir(Workspace(_repo(ARVORE)))

        # `Ajuda.test_fora` não é coletado; a classe e a função solta são. A chave é
        # o caminho a partir de `wyd-ops/`, o mesmo que a página dona cita.
        self.assertEqual(medida.por_arquivo, {"tests/test_um.py": 3})
        self.assertEqual((medida.arquivos_node, medida.casos_node), (1, 2))

    def test_classe_test_por_nome_e_metodo_async_entram_na_conta(self) -> None:
        modulo = (
            "class TestSolto:\n"
            "    async def test_a(self):\n"
            "        pass\n"
            "\n"
            "\n"
            "async def test_b():\n"
            "    pass\n"
            "\n"
            "\n"
            "class Ajuda:\n"
            "    def test_fora(self):\n"
            "        pass\n"
        )

        medida = testes.medir(Workspace(_repo({"wyd-ops/tests/test_coleta.py": modulo})))

        # `TestSolto` é coletada pelo nome (sem herdar de `TestCase`) e o `async` não muda a regra.
        self.assertEqual(medida.por_arquivo, {"tests/test_coleta.py": 2})

    def test_node_conta_so_test_na_coluna_zero_e_so_na_pasta_unitario(self) -> None:
        modulo = 'test("a", () => {});\n  test("indentado", () => {});\nit("b", () => {});\n'
        arvore = {
            "wyd-ops/tests/unitario/um.test.mjs": modulo,
            "wyd-ops/tests/unitario/sub/fora.test.mjs": 'test("x", () => {});\n',
        }

        medida = testes.medir(Workspace(_repo(arvore)))

        # `node --test` conta `test(` no começo da linha; `it(` e o indentado ficam fora, e a
        # varredura de `tests/unitario/` não desce para subpastas.
        self.assertEqual((medida.arquivos_node, medida.casos_node), (1, 1))


class CitacaoTests(unittest.TestCase):
    def test_citacao_divergente_reprova_com_o_numero_medido(self) -> None:
        plano = PLANO_OK.replace("**3 casos**", "**9 casos**")

        resultado = testes.run(Workspace(_repo({**FELIZ, testes.PLANO: plano})))

        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("cita 9, medido 3" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_quebra_por_arquivo_ausente_reprova(self) -> None:
        plano = PLANO_OK.replace(" — `tests/test_um.py` (3, uma classe e uma função)", "")

        resultado = testes.run(Workspace(_repo({**FELIZ, testes.PLANO: plano})))

        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("não cita `tests/test_um.py`" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_quebra_divergente_reprova_com_linha_e_numeros(self) -> None:
        plano = PLANO_OK.replace("`tests/test_um.py` (3,", "`tests/test_um.py` (9,")

        resultado = testes.run(Workspace(_repo({**FELIZ, testes.PLANO: plano})))

        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("`tests/test_um.py` cita 9, medido 3" in problema for problema in resultado.problems),
            resultado.problems,
        )
        # A mensagem localiza o problema na linha da citação, não só no arquivo.
        self.assertTrue(any(f"{testes.PLANO}:3:" in problema for problema in resultado.problems))

    def test_frase_repetida_e_conferida_em_todas_as_ocorrencias(self) -> None:
        mapa = "6 arquivos de teste Python (3 casos).\n6 arquivos de teste Python (4 casos).\n"

        resultado = testes.run(Workspace(_repo({**FELIZ, testes.MAPA: mapa})))

        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("cita 4, medido 3" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_frase_reescrita_reprova_em_vez_de_passar_calada(self) -> None:
        plano = PLANO_OK.replace("a suíte Python tem", "a suíte Python soma")

        resultado = testes.run(Workspace(_repo({**FELIZ, testes.PLANO: plano})))

        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("não encontrei a citação" in problema for problema in resultado.problems),
            resultado.problems,
        )

    def test_arquivo_citado_ausente_reprova_uma_vez_por_citacao(self) -> None:
        resultado = testes.run(Workspace(_repo(ARVORE)))

        self.assertFalse(resultado.ok)
        ausentes = [problema for problema in resultado.problems if "arquivo ausente" in problema]
        self.assertEqual(len(ausentes), len(testes.CITACOES), resultado.problems)
        self.assertTrue(any(testes.PLANO in problema for problema in ausentes))

    def test_resumo_publica_arquivos_casos_e_citacoes_conferidas(self) -> None:
        resultado = testes.run(Workspace(_repo(FELIZ)))

        self.assertTrue(resultado.ok, resultado.problems)
        # Dez citações nas cinco páginas donas, mais a quebra por arquivo do plano.
        self.assertIn("1 arquivo(s) e 3 caso(s) Python", resultado.summary)
        self.assertIn("1 arquivo(s) e 2 caso(s) Node", resultado.summary)
        self.assertIn(f"{len(testes.CITACOES) + 1} citação(ões) conferida(s)", resultado.summary)


class ColetorRealTests(unittest.TestCase):
    def test_contagem_estatica_bate_com_o_coletor(self) -> None:
        # A raiz do repositório é a primeira pasta acima que contém `wyd-ops/pyproject.toml`:
        # contá-la por `parents[N]` quebraria a cada nível de pasta novo deste teste.
        raiz = next(
            pasta
            for pasta in Path(__file__).resolve().parents
            if (pasta / "wyd-ops" / "pyproject.toml").is_file()
        )
        saida = subprocess.run(
            [
                sys.executable,
                "-m",
                "pytest",
                "--collect-only",
                "-q",
                "-p",
                "no:cacheprovider",
                str(raiz / "wyd-ops" / "tests"),
            ],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
        coletados = sum(int(numero) for numero in re.findall(r": (\d+)$", saida, re.M))

        self.assertEqual(coletados, testes.medir(Workspace(raiz)).casos_py)


class ProvaTests(unittest.TestCase):
    def test_prova_completa_passa_e_devolve_a_arvore(self) -> None:
        # Instala um arquivo CRLF: a árvore do repositório é LF, e é o CRLF que prova que a
        # perturbação usa os mesmos offsets da conferência.
        raiz = _repo({chave: valor for chave, valor in FELIZ.items() if chave != testes.MAPA})
        destino = raiz / testes.MAPA
        destino.parent.mkdir(parents=True, exist_ok=True)
        destino.write_bytes((MAPA_OK + "linha extra\n").replace("\n", "\r\n").encode("utf-8"))
        antes = (raiz / testes.MAPA).read_bytes()

        falhas = prova.executar(raiz)

        self.assertEqual(falhas, 0)
        self.assertEqual((raiz / testes.MAPA).read_bytes(), antes)
        raiz = _repo(FELIZ)
        antes = (raiz / testes.PLANO).read_bytes()

        falhas = prova.executar(raiz)

        # Zero falhas só acontece se cada perturbação reprovou e o temporário foi criado e apagado.
        self.assertEqual(falhas, 0)
        self.assertEqual((raiz / testes.PLANO).read_bytes(), antes)
        self.assertFalse((raiz / testes.TESTS / prova.TEMPORARIO).exists())

    def test_prova_falha_quando_o_dominio_nao_reprova(self) -> None:
        raiz = _repo({**ARVORE, testes.PLANO: PLANO_OK})

        with mock.patch.object(testes, "run", return_value=CheckResult("testes", True, "ok")):
            falhas = prova.executar(raiz)

        self.assertGreater(falhas, 0)

    def test_prova_nao_comeca_com_a_arvore_reprovando(self) -> None:
        raiz = _repo(ARVORE)

        falhas = prova.executar(raiz)

        self.assertGreater(falhas, 0)

    def test_caso_novo_sem_a_pasta_de_testes_reprova(self) -> None:
        raiz = _repo({testes.PLANO: PLANO_OK})

        problemas = prova._caso_novo(raiz, testes.medir(Workspace(raiz)))

        self.assertEqual(len(problemas), 1)
        self.assertIn("sem `wyd-ops/tests/`", problemas[0])

    def test_caso_novo_com_temporario_existente_reprova_sem_sobrescrever(self) -> None:
        raiz = _repo(FELIZ)
        temporario = raiz / testes.TESTS / prova.TEMPORARIO
        temporario.write_text("original", encoding="utf-8")

        problemas = prova._caso_novo(raiz, testes.medir(Workspace(raiz)))

        self.assertEqual(len(problemas), 1)
        self.assertIn("já existe", problemas[0])
        self.assertEqual(temporario.read_text(encoding="utf-8"), "original")

    def test_perturbacao_que_nao_altera_o_texto_reprova(self) -> None:
        raiz = _repo(FELIZ)
        caso = next(
            perturbacao
            for perturbacao in prova.casos(raiz, testes.medir(Workspace(raiz)))
            if perturbacao.arquivo == testes.PLANO and "arquivos_py" in perturbacao.rotulo
        )
        # O mesmo intervalo, trocado pelo próprio texto: o arquivo não muda e a prova tem de notar.
        original = (raiz / caso.arquivo).read_bytes().decode("utf-8")
        inocuo = prova.Perturbacao(
            caso.arquivo,
            caso.rotulo,
            caso.inicio,
            caso.fim,
            original[caso.inicio : caso.fim],
            caso.citado,
            caso.medido,
        )

        problemas = prova._conferir(raiz, inocuo)

        self.assertEqual(len(problemas), 1)
        self.assertIn("não alterou o texto", problemas[0])

    def test_casos_conta_um_caso_por_numero_e_um_pela_quebra(self) -> None:
        raiz = _repo(FELIZ)

        casos = prova.casos(raiz, testes.medir(Workspace(raiz)))

        # Dezoito números (oito citações com dois números e duas com um) mais a quebra por arquivo.
        self.assertEqual(len(casos), 19)
        self.assertEqual(
            {caso.arquivo for caso in casos},
            {testes.PLANO, testes.ESTRATEGIA, testes.MAPA, testes.PANORAMA, testes.PROPOSTA},
        )


if __name__ == "__main__":
    unittest.main()
