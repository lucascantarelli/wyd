"""Testes do domínio `provas`: a tabela de prova é contrato verificável, não prosa."""

from __future__ import annotations

import unittest
from pathlib import Path

from wyd_ops.gate.checks import provas
from wyd_ops.gate.workspace import Workspace

from ..arvore import _repo

RAIZ = Path(__file__).resolve().parents[4]
AUDITORIA = "planejamento-0.1.0/wyd-ops/docs/planos/reorganizacao-de-skills.md"
NORMA = "docs/norma.md"
DOC_NORMA = "# Norma\n\n## 1. Regra\n\n## 2. Outra\n\n## Cabeçalho de página\n"


def _auditoria(*ids: str) -> str:
    linhas = "".join(f"| `{i}` | critério |\n" for i in ids)
    return f"# Auditoria\n\n### 7.6 Lacunas de norma dona\n\n| ID | Critério |\n|---|---|\n{linhas}\n"


def _skill(eixo: str, norma: str = f"`{NORMA}` §1", prova: str = "`make gate`") -> str:
    return (
        "---\nname: alvo\ndescription: Use para provar.\n---\n\n# Alvo\n\n"
        f"<!-- prova-por-item: {eixo} -->\n"
        "| Critério | Norma dona | Prova |\n|---|---|---|\n"
        f"| critério | {norma} | {prova} |\n"
    )


class ProvasDoRepositorioTests(unittest.TestCase):
    def test_repo_tem_todos_os_eixos_com_linha_valida(self):
        resultado = provas.run(Workspace(RAIZ))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("13 eixo(s)", resultado.summary)
        self.assertNotIn("0 linha(s)", resultado.summary)

    def test_marcador_sem_tabela_de_tres_colunas_reprova(self):
        raiz = _repo(
            {
                ".agents/skills/comuns/alvo/SKILL.md": (
                    "# Alvo\n\n<!-- prova-por-item: qualidade-design -->\n\n| Critério | Prova |\n|---|---|\n"
                    "| c | `make gate` |\n"
                )
            }
        )
        resultado = provas.run(Workspace(raiz))
        self.assertFalse(resultado.ok)
        self.assertTrue(any("sem tabela" in p for p in resultado.problems), resultado.problems)


class AncoraTests(unittest.TestCase):
    def test_numero_e_titulo_resolvem_no_arquivo_real(self):
        formas = provas._titulos(DOC_NORMA)
        self.assertTrue(provas._resolve_ancora("1", formas))
        self.assertTrue(provas._resolve_ancora("Cabeçalho de página", formas))

    def test_ancora_que_nao_existe_reprova(self):
        raiz = _repo({NORMA: DOC_NORMA, "Makefile": "gate:\n\ttrue\n"})
        problemas = provas._checar_tabela(
            Workspace(raiz),
            provas.Linha("skill.md", 1, "critério", f"`{NORMA}` §9", "`make gate`"),
            set(),
            {},
        )
        self.assertTrue(any("âncora `§9`" in p for p in problemas), problemas)

    def test_norma_inexistente_reprova(self):
        raiz = _repo({NORMA: DOC_NORMA, "Makefile": "gate:\n\ttrue\n"})
        problemas = provas._checar_tabela(
            Workspace(raiz),
            provas.Linha("skill.md", 1, "critério", "`docs/sumiu.md` §1", "`make gate`"),
            set(),
            {},
        )
        self.assertTrue(any("não existe" in p for p in problemas), problemas)

    def test_norma_sem_ancora_reprova(self):
        raiz = _repo({NORMA: DOC_NORMA, "Makefile": "gate:\n\ttrue\n"})
        problemas = provas._checar_tabela(
            Workspace(raiz), provas.Linha("skill.md", 1, "critério", f"`{NORMA}`", "`make gate`"), set(), {}
        )
        self.assertTrue(any("sem âncora" in p for p in problemas), problemas)


class ProvaExecutavelTests(unittest.TestCase):
    def test_make_inexistente_reprova(self):
        raiz = _repo({"Makefile": "gate:\n\ttrue\n"})
        problemas = provas._prova_valida(raiz, "`make inventado`", set())
        self.assertTrue(any("não é alvo" in p for p in problemas), problemas)

    def test_make_existente_passa(self):
        raiz = _repo({"Makefile": "gate:\n\ttrue\n"})
        self.assertEqual(provas._prova_valida(raiz, "`make gate`", set()), [])

    def test_caminho_e_comando_real_passam(self):
        raiz = _repo({NORMA: DOC_NORMA, "Makefile": "gate:\n\ttrue\n"})
        self.assertEqual(provas._prova_valida(raiz, f"`{NORMA}`", set()), [])
        self.assertEqual(provas._prova_valida(raiz, "`git diff --stat`", set()), [])

    def test_placeholder_nao_e_prova(self):
        raiz = _repo({"Makefile": "gate:\n\ttrue\n"})
        problemas = provas._prova_valida(raiz, "`crates/<crate>/tests/`", set())
        self.assertTrue(any("sem comando" in p for p in problemas), problemas)

    def test_lacuna_nao_declarada_reprova(self):
        raiz = _repo({"Makefile": "gate:\n\ttrue\n", AUDITORIA: _auditoria("LAC-SKILL-01")})
        problemas = provas._prova_valida(raiz, "`LAC-SKILL-09`", provas._declaradas(raiz))
        self.assertTrue(any("não está declarada" in p for p in problemas), problemas)
        self.assertEqual(provas._prova_valida(raiz, "`LAC-SKILL-01`", provas._declaradas(raiz)), [])


class CoberturaDeEixoTests(unittest.TestCase):
    def test_eixo_em_skill_que_nao_e_dona_reprova(self):
        raiz = _repo(
            {
                ".agents/skills/comuns/errada/SKILL.md": _skill("testes", f"`{NORMA}` §1"),
                NORMA: DOC_NORMA,
                "Makefile": "gate:\n\ttrue\n",
            }
        )
        resultado = provas.run(Workspace(raiz))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("`errada`" in p and "o dono é" in p for p in resultado.problems), resultado.problems
        )

    def test_manifesto_reprova_lacuna_que_sumiu(self):
        linhas = [
            provas.Linha("s.md", 1, "complexidade e ramos", "`docs/norma.md` §1", "`make gate`"),
            provas.Linha("s.md", 2, "sinal e dono", "`docs/norma.md` §1", "`make gate`"),
        ]
        problemas = provas._manifesto({"LAC-SKILL-04", "LAC-SKILL-05"}, linhas)
        self.assertTrue(any("LAC-SKILL-02" in p and "desapareceu" in p for p in problemas), problemas)

    def test_manifesto_reprova_lacuna_nova(self):
        linhas = [provas.Linha("s.md", 1, "complexidade e ramos", "`docs/norma.md` §1", "`make gate`")]
        problemas = provas._manifesto(
            {"LAC-SKILL-02", "LAC-SKILL-04", "LAC-SKILL-05", "LAC-SKILL-99"}, linhas
        )
        self.assertTrue(any("LAC-SKILL-99" in p and "sem manifesto" in p for p in problemas), problemas)

    def test_eixo_ausente_reprova(self):
        raiz = _repo(
            {
                ".agents/skills/comuns/revisar-codigo/SKILL.md": _skill("qualidade-design", f"`{NORMA}` §1"),
                NORMA: DOC_NORMA,
                "Makefile": "gate:\n\ttrue\n",
            }
        )
        resultado = provas.run(Workspace(raiz))
        self.assertFalse(resultado.ok)
        self.assertTrue(any("sem tabela de prova" in p for p in resultado.problems), resultado.problems)
