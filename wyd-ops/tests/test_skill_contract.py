"""Contrato das skills: código, template, formulários e skills em disco falam a mesma lista."""

from __future__ import annotations

import re
import unittest
from pathlib import Path

from wyd_ops.gate.checks import skills
from wyd_ops.gate.workspace import Workspace

from .gate.arvore import _repo as _arvore

RAIZ = Path(__file__).resolve().parents[2]
TEMPLATE = RAIZ / "planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md"
INVENTARIO = RAIZ / "planejamento-0.1.0/wyd-ops/docs/planos/verificacao-de-skills-e-integracoes.md"
PASTA_SKILLS = RAIZ / ".agents/skills"
FORMULARIOS = RAIZ / ".github/ISSUE_TEMPLATE"


def _skills_do_template() -> set[str]:
    texto = TEMPLATE.read_text(encoding="utf-8")
    secao = texto.split("## 3. Skills", 1)[1].split("## 4.", 1)[0]
    return set(re.findall(r"^\|\s*`([^`]+)`\s*\|", secao, re.M))


def _formulario(*nomes: str) -> str:
    opcoes = "".join(f"        - {nome}\n" for nome in nomes)
    return (
        "name: Tarefa\nbody:\n  - type: dropdown\n    id: skill_principal\n"
        f"    attributes:\n      options:\n{opcoes}    validations:\n      required: true\n"
    )


LINK_ROTEADOR = re.compile(r"\[`([^`]+)`\]\(([^)]+SKILL\.md)\)")
ETAPAS = {"execution", "plan", "review", "test"}


def _skills_em_disco(pasta: Path) -> dict[str, Path]:
    return {arquivo.parent.name: arquivo for arquivo in pasta.rglob("SKILL.md")}


def _skills_no_roteador(pasta: Path) -> dict[str, str]:
    texto = (pasta / "README.md").read_text(encoding="utf-8")
    return {achado.group(1): achado.group(2) for achado in LINK_ROTEADOR.finditer(texto)}


def _profundidade_invalida(pasta: Path) -> list[str]:
    problemas: list[str] = []
    for arquivo in sorted(pasta.rglob("SKILL.md")):
        partes = arquivo.relative_to(pasta).parts
        rel = "/".join(partes)
        if partes[0] == "comuns":
            if len(partes) != 3:
                problemas.append(f"{rel}: `comuns/` aceita só `comuns/<skill>/SKILL.md`")
            continue
        if not partes[0].startswith("wyd-"):
            problemas.append(f"{rel}: fora de `comuns/` e de `wyd-<sistema>/`")
            continue
        if len(partes) == 3:
            continue
        if len(partes) != 4:
            problemas.append(f"{rel}: profundidade fora do padrão `wyd-<sistema>/[<etapa>/]<skill>/SKILL.md`")
            continue
        if partes[1] not in ETAPAS:
            problemas.append(f"{rel}: etapa `{partes[1]}` fora de {sorted(ETAPAS)}")
    return problemas


def _template(*nomes: str) -> str:
    linhas = "".join(f"| `{nome}` | disco |\n" for nome in nomes)
    return (
        f"# Template\n\n## 3. Skills — lista fechada\n\n| Skill | Onde existe |\n|---|---|\n{linhas}\n"
        "## 4. Regras\n"
    )


class ContratoDeSkillsTests(unittest.TestCase):
    def test_gate_le_o_template_e_os_formularios_sem_divergencia(self):
        problemas: list[str] = []
        nomes = skills.lista_fechada(Workspace(RAIZ), problemas)
        self.assertEqual(problemas, [])
        self.assertEqual(nomes, _skills_do_template())

    def test_formulario_que_oferece_a_mais_reprova(self):
        raiz = _arvore(
            {
                "planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md": _template("planejar-sistema"),
                ".github/ISSUE_TEMPLATE/tarefa.yml": _formulario("planejar-sistema", "skill-inventada"),
            }
        )
        problemas: list[str] = []
        skills.lista_fechada(Workspace(raiz), problemas)
        self.assertTrue(any("skill-inventada" in p and "fora da lista" in p for p in problemas))

    def test_formulario_que_omite_a_skill_do_template_reprova(self):
        raiz = _arvore(
            {
                "planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md": _template(
                    "planejar-sistema", "auditar-planejamento"
                ),
                ".github/ISSUE_TEMPLATE/tarefa.yml": _formulario("planejar-sistema"),
            }
        )
        problemas: list[str] = []
        skills.lista_fechada(Workspace(raiz), problemas)
        self.assertTrue(any("auditar-planejamento" in p and "não oferece" in p for p in problemas))

    def test_formulario_sem_o_campo_skill_principal_reprova(self):
        raiz = _arvore(
            {
                "planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md": _template("planejar-sistema"),
                ".github/ISSUE_TEMPLATE/tarefa.yml": (
                    "name: Tarefa\nbody:\n  - type: input\n    id: contexto\n"
                    "    attributes:\n      label: Contexto\n"
                ),
            }
        )
        resultado = skills.run(Workspace(raiz))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("tarefa.yml" in p and "sem o campo `skill_principal`" in p for p in resultado.problems),
            resultado.problems,
        )

    def test_secao_de_skills_vazia_reprova(self):
        raiz = _arvore(
            {
                "planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md": (
                    "# Template\n\n## 3. Skills — lista fechada\n\n"
                    "Nenhuma skill cadastrada ainda.\n\n## 4. Regras\n"
                ),
                ".github/ISSUE_TEMPLATE/tarefa.yml": _formulario("planejar-sistema"),
            }
        )
        resultado = skills.run(Workspace(raiz))
        self.assertFalse(resultado.ok)
        self.assertTrue(
            any("template-de-issue.md" in p and "não lista nenhuma skill" in p for p in resultado.problems),
            resultado.problems,
        )

    def test_todo_formulario_oferece_a_lista_fechada(self):
        nomes = skills.lista_fechada(Workspace(RAIZ), [])
        formularios = sorted(arquivo for arquivo in FORMULARIOS.glob("*.yml") if arquivo.name != "config.yml")
        for formulario in formularios:
            texto = formulario.read_text(encoding="utf-8")
            for nome in sorted(nomes):
                self.assertIn(nome, texto, f"{formulario.name} não oferece {nome}")

    def test_toda_skill_em_disco_tem_nome_e_frontmatter(self):
        arquivos = sorted(PASTA_SKILLS.rglob("SKILL.md"))
        self.assertGreaterEqual(len(arquivos), 20, "árvore de skills menor que o esperado")
        nomes: list[str] = []
        for arquivo in arquivos:
            pasta = arquivo.parent.name
            texto = arquivo.read_text(encoding="utf-8")
            achado = re.search(r"^name:\s*(\S+)\s*$", texto, re.M)
            self.assertIsNotNone(achado, f"{arquivo} sem frontmatter name")
            self.assertEqual(achado.group(1), pasta, f"{arquivo}: name diverge da pasta")
            descricao = re.search(r"^description:\s*(\S.+)$", texto, re.M)
            self.assertIsNotNone(descricao, f"{arquivo} sem frontmatter description")
            self.assertIn("Use ", descricao.group(1), f"{arquivo}: description sem gatilho de uso")
            nomes.append(pasta)
        duplicadas = sorted({nome for nome in nomes if nomes.count(nome) > 1})
        self.assertEqual(duplicadas, [], f"skill duplicada na árvore: {duplicadas}")

    def test_comuns_tem_o_fluxo_de_execucao(self):
        for nome in (
            "executar-issue",
            "revisar-entrega",
            "escrever-testes",
            "usar-memoria",
            "pensar-em-etapas",
        ):
            self.assertTrue(
                (PASTA_SKILLS / "comuns" / nome / "SKILL.md").is_file(),
                f"comuns/{nome}/SKILL.md não existe",
            )
        executar = (PASTA_SKILLS / "comuns" / "executar-issue" / "SKILL.md").read_text(encoding="utf-8")
        for etapa in (
            "gh issue view",
            "gh pr checks",
            "make gate-fast",
            "make gate",
            "add_observations",
        ):
            self.assertIn(etapa, executar, f"executar-issue não cobre `{etapa}`")

    def test_skills_comuns_nao_ficam_na_raiz(self):
        soltas = sorted(
            pasta.name
            for pasta in PASTA_SKILLS.iterdir()
            if pasta.is_dir() and (pasta / "SKILL.md").is_file()
        )
        self.assertEqual(soltas, [], f"skill fora de comuns/ ou de wyd-<sistema>/: {soltas}")

    def test_inventario_cita_todas_as_skills(self):
        texto = INVENTARIO.read_text(encoding="utf-8")
        for nome in sorted(skills.lista_fechada(Workspace(RAIZ), [])):
            self.assertIn(f"`{nome}`", texto)

    def test_formulario_sem_campo_acionavel_reprova(self):
        raiz = _arvore(
            {
                "planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md": _template("planejar-sistema"),
                ".github/ISSUE_TEMPLATE/tarefa.yml": _formulario("planejar-sistema"),
            }
        )
        problemas: list[str] = []
        skills.lista_fechada(Workspace(raiz), problemas)
        for campo in ("mcp", "integracoes", "evidencia"):
            self.assertTrue(
                any(f"`{campo}`" in p and "formulário sem o campo" in p for p in problemas),
                problemas,
            )

    def test_formulario_sem_labels_reprova(self):
        raiz = _arvore(
            {
                "planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md": _template("planejar-sistema"),
                ".github/ISSUE_TEMPLATE/tarefa.yml": _formulario("planejar-sistema"),
            }
        )
        problemas: list[str] = []
        skills.lista_fechada(Workspace(raiz), problemas)
        self.assertTrue(any("`labels:`" in p for p in problemas), problemas)

    def test_pr_template_exige_registro_da_skill(self):
        texto = (RAIZ / ".github/pull_request_template.md").read_text(encoding="utf-8")
        self.assertIn("## Skills carregadas", texto)
        self.assertIn("Skill obrigatória da issue", texto)


class CoberturaDoRoteadorTests(unittest.TestCase):
    """Toda skill em disco tem entrada no roteador, e nenhum link do roteador é órfão."""

    def test_roteador_e_disco_cobrem_um_ao_outro(self):
        problemas: list[str] = []
        medidos = skills.roteador(Workspace(RAIZ), problemas)
        self.assertEqual(problemas, [])
        em_disco = _skills_em_disco(PASTA_SKILLS)
        no_roteador = _skills_no_roteador(PASTA_SKILLS)
        self.assertEqual(medidos, len(no_roteador))
        self.assertEqual(sorted(set(em_disco)), sorted(set(no_roteador)))
        for nome, alvo in no_roteador.items():
            if nome not in em_disco:
                continue
            self.assertEqual(
                (PASTA_SKILLS / alvo).resolve(),
                em_disco[nome].resolve(),
                f"roteador aponta `{nome}` para {alvo}, não para o SKILL.md da skill",
            )

    def test_orfa_e_link_quebrado_reprovam_na_arvore_sintetica(self):
        raiz = _arvore(
            {
                ".agents/skills/README.md": (
                    "# Roteador\n\n"
                    "| Tarefa | Skill |\n|---|---|\n"
                    "| a | [`a`](comuns/a/SKILL.md) |\n"
                    "| fantasma | [`fantasma`](comuns/fantasma/SKILL.md) |\n"
                ),
                ".agents/skills/comuns/a/SKILL.md": "---\nname: a\n---\n",
                ".agents/skills/comuns/b/SKILL.md": "---\nname: b\n---\n",
            }
        )
        problemas: list[str] = []
        medidos = skills.roteador(Workspace(raiz), problemas)
        self.assertEqual(medidos, 2)
        self.assertTrue(any("`b`" in p and "sem linha no roteador" in p for p in problemas), problemas)
        self.assertTrue(any("fantasma" in p and "não existe" in p for p in problemas), problemas)

    def test_roteador_ausente_reprova(self):
        raiz = _arvore({".agents/skills/comuns/a/SKILL.md": "---\nname: a\n---\n"})
        problemas: list[str] = []
        skills.roteador(Workspace(raiz), problemas)
        self.assertTrue(any("roteador das skills não existe" in p for p in problemas), problemas)

    def test_linha_que_leva_a_outra_skill_reprova(self):
        raiz = _arvore(
            {
                ".agents/skills/README.md": (
                    "# Roteador\n\n| Tarefa | Skill |\n|---|---|\n"
                    "| a | [`a`](comuns/b/SKILL.md) |\n"
                    "| b | [`b`](comuns/b/SKILL.md) |\n"
                ),
                ".agents/skills/comuns/a/SKILL.md": "---\nname: a\n---\n",
                ".agents/skills/comuns/b/SKILL.md": "---\nname: b\n---\n",
            }
        )
        problemas: list[str] = []
        skills.roteador(Workspace(raiz), problemas)
        self.assertTrue(any("é a skill `b`" in p for p in problemas), problemas)

    def test_profundidade_das_pastas_e_uniforme(self):
        self.assertEqual(_profundidade_invalida(PASTA_SKILLS), [])

    def test_profundidade_fora_do_padrao_reprova_na_arvore_sintetica(self):
        raiz = _arvore(
            {
                ".agents/skills/comuns/a/SKILL.md": "---\nname: a\n---\n",
                ".agents/skills/comuns/c/extra/SKILL.md": "---\nname: extra\n---\n",
                ".agents/skills/wyd-x/execution/tick/SKILL.md": "---\nname: tick\n---\n",
                ".agents/skills/wyd-x/errado/tick/SKILL.md": "---\nname: tick2\n---\n",
                ".agents/skills/wyd-x/execution/nivel/fundo/SKILL.md": "---\nname: fundo\n---\n",
            }
        )
        problemas = _profundidade_invalida(raiz / ".agents/skills")
        self.assertEqual(len(problemas), 3, problemas)
        self.assertTrue(any("comuns/c/extra" in p for p in problemas), problemas)
        self.assertTrue(any("errado" in p for p in problemas), problemas)
        self.assertTrue(any("nivel/fundo" in p for p in problemas), problemas)


class CaminhosCitadosTests(unittest.TestCase):
    """Caminho citado em SKILL.md tem de existir: skill que aponta para arquivo movido mente."""

    def test_skill_do_repo_nao_cita_caminho_inexistente(self):
        problemas: list[str] = []
        medidos = skills.caminhos_citados(Workspace(RAIZ), problemas)
        self.assertEqual(problemas, [])
        self.assertGreater(medidos, 0)

    def test_caminho_inexistente_reprova_placeholder_e_pasta_ficam_fora(self):
        raiz = _arvore(
            {
                ".agents/skills/comuns/exemplo/SKILL.md": (
                    "# Exemplo\n\n"
                    "- bom: `.agents/skills/comuns/exemplo/SKILL.md`\n"
                    "- podre: `planejamento-0.1.0/sumiu.md`\n"
                    "- placeholder: `planejamento-0.1.0/wyd-db/migrations/NNNN_slug.md`\n"
                    "- pasta prevista: `crates/wyd-db/tests/`\n"
                ),
                "planejamento-0.1.0/leiame.md": "# Leiame\n",
            }
        )
        problemas: list[str] = []
        medidos = skills.caminhos_citados(Workspace(raiz), problemas)
        self.assertEqual(medidos, 2, problemas)
        self.assertEqual(len(problemas), 1, problemas)
        self.assertIn("planejamento-0.1.0/sumiu.md", problemas[0])

    def test_dominio_skills_conta_caminho_conferido(self):
        resultado = skills.run(Workspace(RAIZ))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("citação(ões) de caminho", resultado.summary)


class NomesSoltosTests(unittest.TestCase):
    """`OPS-06`: nome solto com extensão é caminho — resolve ou reprova; homônimo fica fora."""

    def test_repo_nao_tem_nome_solto_sem_alvo(self):
        problemas: list[str] = []
        medidos = skills.nomes_soltos(Workspace(RAIZ), problemas)
        self.assertEqual(problemas, [])
        # Medido em 2026-12-09: o Compose passou a três arquivos — `docker-compose.monitoring.yml`
        # entra na citação das skills e `docker-compose.dev.yml` sai, com a ausência declarada no
        # `AGENTS.md`. As tabelas de prova e o homônimo de `SKILL.md` continuam fora da medida.
        # Recontado em 2026-12-11: `wyd-portal/AGENTS.md` entrou no repositório e é homônimo do da
        # raiz, então as 6 citações de `AGENTS.md` saíram de "conferido" para "ambíguo" (59→53 e
        # 10→16). O nome passa a resolver só por caminho, como já acontece com `Cargo.toml`.
        self.assertEqual(medidos, (53, 16, 2))

    def test_nome_unico_no_repositorio_e_conferido(self):
        raiz = _arvore(
            {
                ".agents/skills/comuns/x/SKILL.md": "# X\n\nVeja `plano.md` §2.\n",
                "planejamento-0.1.0/plano.md": "# Plano\n",
            }
        )
        problemas: list[str] = []
        medidos = skills.nomes_soltos(Workspace(raiz), problemas)
        self.assertEqual(medidos, (1, 0, 0), problemas)

    def test_nome_que_nao_existe_no_repositorio_reprova(self):
        raiz = _arvore({".agents/skills/comuns/x/SKILL.md": "# X\n\nVeja `planos-migrados.md` §2.\n"})
        problemas: list[str] = []
        medidos = skills.nomes_soltos(Workspace(raiz), problemas)
        self.assertEqual(medidos, (0, 0, 0))
        self.assertTrue(any("planos-migrados.md" in p for p in problemas), problemas)

    def test_homonimo_fica_fora_da_medida(self):
        raiz = _arvore(
            {
                ".agents/skills/comuns/x/SKILL.md": "# X\n\nVeja `lacunas.md`.\n",
                "planejamento-0.1.0/wyd-a/lacunas.md": "# A\n",
                "planejamento-0.1.0/wyd-b/lacunas.md": "# B\n",
            }
        )
        problemas: list[str] = []
        medidos = skills.nomes_soltos(Workspace(raiz), problemas)
        self.assertEqual(medidos, (0, 1, 0), problemas)

    def test_payload_trava_e_nome_sem_extensao_ficam_fora(self):
        raiz = _arvore(
            {
                ".agents/skills/comuns/x/SKILL.md": (
                    "# X\n\n`Itemname.bin`, `memory.lock` e `Makefile` não são caminho do repo.\n"
                )
            }
        )
        problemas: list[str] = []
        self.assertEqual(skills.nomes_soltos(Workspace(raiz), problemas), (0, 0, 0))
        self.assertEqual(problemas, [])

    def test_agents_md_entra_na_conferencia(self):
        raiz = _arvore({"AGENTS.md": "# AGENTS\n\nLeia `plano.md` antes.\n"})
        problemas: list[str] = []
        medidos = skills.nomes_soltos(Workspace(raiz), problemas)
        self.assertEqual(medidos, (0, 0, 0))
        self.assertTrue(any("AGENTS.md" in p and "plano.md" in p for p in problemas), problemas)

    def test_ausencia_declarada_no_item_nao_reprova(self):
        raiz = _arvore(
            {
                "AGENTS.md": (
                    "# AGENTS\n\n"
                    "- O site não se configura por `mkdocs.yml`: tema e montagem vivem em `wyd-docs/`.\n"
                    "- `full-workflow.yml` não existe desde 2026-11-26.\n"
                )
            }
        )
        problemas: list[str] = []
        medidos = skills.nomes_soltos(Workspace(raiz), problemas)
        self.assertEqual(medidos, (0, 0, 2), problemas)
        self.assertEqual(problemas, [])


def _verificacao(*linhas: str) -> str:
    corpo = "".join(f"| {esquerda} | {direita} |\n" for esquerda, direita in linhas)
    return (
        "# Verificação de skills e integrações — planejamento\n\n"
        "## 2. Inventário de skills\n\n"
        "### 2.1 Cobertura: nomes declaráveis e SKILL.md em disco\n\n"
        "| Skill | Carregador nomeado |\n|---|---|\n"
        f"{corpo}\n## 3. Matriz de skill-loading por trabalho\n"
    )


DOC_VERIFICACAO = "planejamento-0.1.0/wyd-ops/docs/planos/verificacao-de-skills-e-integracoes.md"


class RecursosInternosTests(unittest.TestCase):
    """Decisão B (`Q-SKILL-1`): recurso interno existe em disco e tem carregador nomeado."""

    def test_tabela_do_repo_confere_com_o_disco(self):
        problemas: list[str] = []
        declaraveis = skills.lista_fechada(Workspace(RAIZ), problemas)
        medidos = skills.recursos_internos(Workspace(RAIZ), problemas, declaraveis)
        self.assertEqual(problemas, [])
        self.assertEqual(medidos, 28)
        disco = set(_skills_em_disco(PASTA_SKILLS))
        self.assertEqual(medidos, len(disco - declaraveis))

    def test_nome_classificado_que_nao_existe_no_disco_reprova(self):
        raiz = _arvore(
            {
                DOC_VERIFICACAO: _verificacao(
                    ("`interna`", "`carregadora`"), ("`fantasma`", "`carregadora`")
                ),
                ".agents/skills/comuns/interna/SKILL.md": "---\nname: interna\n---\n",
                ".agents/skills/comuns/carregadora/SKILL.md": "---\nname: carregadora\n---\n",
            }
        )
        problemas: list[str] = []
        skills.recursos_internos(Workspace(raiz), problemas, set())
        self.assertTrue(any("fantasma" in p and "não existe" in p for p in problemas), problemas)

    def test_skill_de_disco_fora_da_tabela_reprova(self):
        raiz = _arvore(
            {
                DOC_VERIFICACAO: _verificacao(("`interna`", "`carregadora`")),
                ".agents/skills/comuns/interna/SKILL.md": "---\nname: interna\n---\n",
                ".agents/skills/comuns/carregadora/SKILL.md": "---\nname: carregadora\n---\n",
                ".agents/skills/wyd-x/execution/esquecida/SKILL.md": "---\nname: esquecida\n---\n",
            }
        )
        problemas: list[str] = []
        skills.recursos_internos(Workspace(raiz), problemas, set())
        self.assertTrue(any("esquecida" in p and "tabela" in p for p in problemas), problemas)

    def test_linha_sem_carregador_reprova(self):
        raiz = _arvore(
            {
                DOC_VERIFICACAO: _verificacao(("`interna`", "—")),
                ".agents/skills/comuns/interna/SKILL.md": "---\nname: interna\n---\n",
            }
        )
        problemas: list[str] = []
        skills.recursos_internos(Workspace(raiz), problemas, set())
        self.assertTrue(any("sem carregador" in p for p in problemas), problemas)

    def test_carregador_inventado_reprova(self):
        raiz = _arvore(
            {
                DOC_VERIFICACAO: _verificacao(("`interna`", "`ninguem`")),
                ".agents/skills/comuns/interna/SKILL.md": "---\nname: interna\n---\n",
            }
        )
        problemas: list[str] = []
        skills.recursos_internos(Workspace(raiz), problemas, set())
        self.assertTrue(any("ninguem" in p and "carregador" in p for p in problemas), problemas)

    def test_nome_declaravel_na_tabela_reprova(self):
        raiz = _arvore(
            {
                DOC_VERIFICACAO: _verificacao(("`planejar-sistema`", "`executar-issue`")),
                ".agents/skills/comuns/planejar-sistema/SKILL.md": "---\nname: p\n---\n",
                ".agents/skills/comuns/executar-issue/SKILL.md": "---\nname: e\n---\n",
            }
        )
        problemas: list[str] = []
        skills.recursos_internos(Workspace(raiz), problemas, {"planejar-sistema"})
        self.assertTrue(any("`planejar-sistema`" in p and "lista fechada" in p for p in problemas), problemas)

    def test_pagina_ausente_reprova(self):
        raiz = _arvore({".agents/skills/comuns/interna/SKILL.md": "---\nname: interna\n---\n"})
        problemas: list[str] = []
        skills.recursos_internos(Workspace(raiz), problemas, set())
        self.assertTrue(any("não existe" in p and "classificação" in p for p in problemas), problemas)

    def test_pagina_sem_secao_2_1_reprova(self):
        raiz = _arvore(
            {
                DOC_VERIFICACAO: "# Verificação — fixture\n\n## 2. Inventário\n\nsem classificação.\n",
                ".agents/skills/comuns/interna/SKILL.md": "---\nname: interna\n---\n",
            }
        )
        problemas: list[str] = []
        skills.recursos_internos(Workspace(raiz), problemas, set())
        self.assertTrue(any("sem a seção" in p for p in problemas), problemas)

    def test_pagina_sem_tabela_reprova(self):
        raiz = _arvore(
            {
                DOC_VERIFICACAO: (
                    "# Verificação — fixture\n\n### 2.1 Cobertura\n\nProsa sem tabela.\n\n## 3. Matriz\n"
                ),
                ".agents/skills/comuns/interna/SKILL.md": "---\nname: interna\n---\n",
            }
        )
        problemas: list[str] = []
        skills.recursos_internos(Workspace(raiz), problemas, set())
        self.assertTrue(any("sem a tabela" in p for p in problemas), problemas)

    def test_pasta_de_skills_ausente_reprova_por_nome(self):
        raiz = _arvore({DOC_VERIFICACAO: _verificacao(("`interna`", "`carregadora`"))})
        problemas: list[str] = []
        skills.recursos_internos(Workspace(raiz), problemas, set())
        self.assertTrue(any("`interna`" in p and "não existe" in p for p in problemas), problemas)

    def test_pasta_ausente_com_tabela_vazia_nao_reprova(self):
        raiz = _arvore({DOC_VERIFICACAO: _verificacao()})
        problemas: list[str] = []
        skills.recursos_internos(Workspace(raiz), problemas, set())
        self.assertEqual(problemas, [])

    def test_carregador_que_nao_cita_a_skill_reprova(self):
        raiz = _arvore(
            {
                DOC_VERIFICACAO: _verificacao(("`interna`", "`carregadora`")),
                ".agents/skills/comuns/interna/SKILL.md": "---\nname: interna\n---\n",
                ".agents/skills/comuns/carregadora/SKILL.md": (
                    "---\nname: carregadora\n---\n\n# Carregadora\n\nSó prosa.\n"
                ),
            }
        )
        problemas: list[str] = []
        skills.recursos_internos(Workspace(raiz), problemas, {"carregadora"})
        self.assertTrue(any("não cita" in p and "interna" in p for p in problemas), problemas)

    def test_carregador_que_nomeia_a_skill_passa(self):
        raiz = _arvore(
            {
                DOC_VERIFICACAO: _verificacao(("`interna-tick`", "`carregadora`")),
                ".agents/skills/comuns/interna-tick/SKILL.md": "---\nname: interna-tick\n---\n",
                ".agents/skills/comuns/carregadora/SKILL.md": (
                    "---\nname: carregadora\n---\n\n# Carregadora\n\nLeia `interna-tick` antes de escrever.\n"
                ),
            }
        )
        problemas: list[str] = []
        skills.recursos_internos(Workspace(raiz), problemas, {"carregadora"})
        self.assertEqual(problemas, [])

    def test_carregador_de_cloud_nao_tem_texto_para_conferir(self):
        raiz = _arvore(
            {
                DOC_VERIFICACAO: _verificacao(("`interna`", "`skill-cloud`")),
                ".agents/skills/comuns/interna/SKILL.md": "---\nname: interna\n---\n",
            }
        )
        problemas: list[str] = []
        skills.recursos_internos(Workspace(raiz), problemas, {"skill-cloud"})
        self.assertEqual(problemas, [])

    def test_carregador_que_cita_o_roteador_passa(self):
        raiz = _arvore(
            {
                DOC_VERIFICACAO: _verificacao(("`interna`", "`carregadora`")),
                ".agents/skills/comuns/interna/SKILL.md": "---\nname: interna\n---\n",
                ".agents/skills/comuns/carregadora/SKILL.md": (
                    "---\nname: carregadora\n---\n\n# Carregadora\n\n"
                    "Escolha a skill de sistema no roteador `.agents/skills/README.md`.\n"
                ),
            }
        )
        problemas: list[str] = []
        skills.recursos_internos(Workspace(raiz), problemas, {"carregadora"})
        self.assertEqual(problemas, [])


if __name__ == "__main__":
    unittest.main()
