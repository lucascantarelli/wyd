"""Testes do check de configuração do editor (`checks/ide.py`).

Cada caso parte da árvore mínima que passa (um `Makefile` com `UI_EXCLUIDA`, dois
crates portáteis e um excluído) e introduz **um** defeito por vez: o defeito tem de
aparecer na lista, e a árvore intacta tem de devolver lista vazia. Sem o caso feliz, os
demais só provariam que o check reclama de alguma coisa.
"""

from __future__ import annotations

import json
import unittest

from wyd_ops.gate.checks import ide

from ..arvore import _repo

MAKEFILE = """UI_EXCLUIDA := --exclude wyd-ui

gate-fast:
\techo ok

test-gate:
\techo ok
"""

CARGO_COM_ALVO = """[package]
name = "wyd-a"

[[test]]
name = "sistema"
path = "tests/sistema.rs"
"""

CARGO_SIMPLES = """[package]
name = "wyd-b"
"""

EXTENSOES = {
    "recommendations": ["rust-lang.rust-analyzer"],
    "unwantedRecommendations": [],
}

SETTINGS = {
    "rust-analyzer.check.command": "clippy",
    "[rust]": {
        "editor.defaultFormatter": "rust-lang.rust-analyzer",
        "editor.formatOnSave": True,
    },
    "search.exclude": {"**/target": True},
}

TASKS = {
    "version": "2.0.0",
    "inputs": [
        {
            "id": "crate",
            "type": "pickString",
            "options": ["wyd-a", "wyd-b"],
        }
    ],
    "tasks": [
        {
            "label": "gate: fast",
            "type": "shell",
            "command": "make gate-fast",
        },
        {
            "label": "rust: check do crate",
            "type": "shell",
            "command": "cargo check --manifest-path crates/${input:crate}/Cargo.toml",
        },
        {
            "label": "agregada",
            "dependsOn": ["rust: check do crate"],
            "dependsOrder": "sequence",
        },
    ],
}

LAUNCH = {
    "version": "0.2.0",
    "inputs": [
        {
            "id": "crate",
            "type": "pickString",
            "options": ["wyd-a", "wyd-b"],
        }
    ],
    "configurations": [
        {
            "name": "Debug: teste",
            "type": "lldb",
            "request": "launch",
            "cargo": {
                "args": ["test", "--test", "sistema", "--no-run"],
                "cwd": "${workspaceFolder}/crates/wyd-a",
            },
        },
        {
            "name": "Debug: genérica",
            "type": "lldb",
            "request": "launch",
            "cargo": {
                "args": ["test", "--lib", "--no-run"],
                "cwd": "${workspaceFolder}/crates/${input:crate}",
            },
        },
    ],
}


def _arvore(
    *,
    settings: dict | str | None = None,
    tasks: dict | None = None,
    launch: dict | None = None,
    extensoes: dict | None = None,
) -> dict[str, str]:
    """Arquivos da árvore mínima; cada argumento substitui um dos quatro JSONC."""
    dados = {
        "Makefile": MAKEFILE,
        "crates/wyd-a/Cargo.toml": CARGO_COM_ALVO,
        "crates/wyd-a/tests/sistema.rs": "",
        "crates/wyd-b/Cargo.toml": CARGO_SIMPLES,
        "crates/wyd-ui/Cargo.toml": CARGO_SIMPLES,
    }
    escolhas = {
        ".vscode/settings.json": SETTINGS if settings is None else settings,
        ".vscode/tasks.json": TASKS if tasks is None else tasks,
        ".vscode/launch.json": LAUNCH if launch is None else launch,
        ".vscode/extensions.json": EXTENSOES if extensoes is None else extensoes,
    }
    for caminho, conteudo in escolhas.items():
        dados[caminho] = conteudo if isinstance(conteudo, str) else json.dumps(conteudo)
    return dados


class ArvoreSadiaTests(unittest.TestCase):
    def test_arvore_minima_passa(self):
        self.assertEqual(ide.conferir(_repo(_arvore())), [])

    def test_comentario_em_jsonc_nao_quebra_o_parse(self):
        bruto = (
            '{\n  // comentário de workspace\n  "search.exclude": {"**/target": true},\n'
            '  "[rust]": {"editor.defaultFormatter": "rust-lang.rust-analyzer",'
            ' "editor.formatOnSave": true}\n}\n'
        )
        self.assertEqual(ide.conferir(_repo(_arvore(settings=bruto))), [])


class ExtensaoTests(unittest.TestCase):
    def test_picker_com_crate_que_nao_existe_reprova(self):
        tarefas = json.loads(json.dumps(TASKS))
        tarefas["inputs"][0]["options"] = ["wyd-a", "wyd-b", "wyd-morto"]
        problemas = ide.conferir(_repo(_arvore(tasks=tarefas)))
        self.assertTrue(any("sobra: wyd-morto" in p for p in problemas), problemas)

    def test_picker_sem_o_crate_portavel_reprova(self):
        tarefas = json.loads(json.dumps(TASKS))
        tarefas["inputs"][0]["options"] = ["wyd-a"]
        problemas = ide.conferir(_repo(_arvore(tasks=tarefas)))
        self.assertTrue(any("falta: wyd-b" in p for p in problemas), problemas)

    def test_crate_excluido_no_makefile_nao_entra_no_picker(self):
        tarefas = json.loads(json.dumps(TASKS))
        tarefas["inputs"][0]["options"] = ["wyd-a", "wyd-b", "wyd-ui"]
        problemas = ide.conferir(_repo(_arvore(tasks=tarefas)))
        self.assertTrue(any("sobra: wyd-ui" in p for p in problemas), problemas)

    def test_chave_sem_origem_reprova(self):
        ajustes = dict(SETTINGS)
        ajustes["rust-analyzer.inventada"] = True
        problemas = ide.conferir(_repo(_arvore(settings=ajustes)))
        self.assertTrue(any("sem origem" in p for p in problemas), problemas)

    def test_chave_de_extensao_nao_recomendada_reprova(self):
        ajustes = dict(SETTINGS)
        ajustes["lldb.launch.sourceLanguages"] = ["rust"]
        problemas = ide.conferir(_repo(_arvore(settings=ajustes)))
        self.assertTrue(any("vadimcn.vscode-lldb" in p for p in problemas), problemas)

    def test_extensao_que_formata_sem_default_reprova(self):
        ajustes = dict(SETTINGS)
        ajustes["[rust]"] = {"editor.formatOnSave": True}
        problemas = ide.conferir(_repo(_arvore(settings=ajustes)))
        self.assertTrue(any("editor.defaultFormatter" in p for p in problemas), problemas)

    def test_chave_de_mitigacao_de_extensao_indesejada_passa(self):
        ajustes = dict(SETTINGS)
        ajustes["vitest.configSearchPatternExclude"] = "{**/node_modules/**,**/deprecated/**}"
        extensoes = {
            "recommendations": ["rust-lang.rust-analyzer"],
            "unwantedRecommendations": ["vitest.explorer"],
        }
        self.assertEqual(ide.conferir(_repo(_arvore(settings=ajustes, extensoes=extensoes))), [])

    def test_extensao_recomendada_e_indesejada_reprova(self):
        extensoes = {
            "recommendations": ["rust-lang.rust-analyzer"],
            "unwantedRecommendations": ["rust-lang.rust-analyzer"],
        }
        problemas = ide.conferir(_repo(_arvore(extensoes=extensoes)))
        self.assertTrue(any("unwantedRecommendations" in p for p in problemas), problemas)


class AlvoVivoTests(unittest.TestCase):
    def test_task_com_alvo_de_make_inexistente_reprova(self):
        tarefas = json.loads(json.dumps(TASKS))
        tarefas["tasks"][0]["command"] = "make gate"
        problemas = ide.conferir(_repo(_arvore(tasks=tarefas)))
        self.assertTrue(any("`make gate`" in p for p in problemas), problemas)

    def test_task_com_script_inexistente_reprova(self):
        tarefas = json.loads(json.dumps(TASKS))
        tarefas["tasks"][0]["command"] = "bash wyd-ops/scripts/ci/nao-existe.sh"
        problemas = ide.conferir(_repo(_arvore(tasks=tarefas)))
        self.assertTrue(any("não existe" in p for p in problemas), problemas)

    def test_task_com_dependencia_sem_label_reprova(self):
        tarefas = json.loads(json.dumps(TASKS))
        tarefas["tasks"][2]["dependsOn"] = ["fantasma"]
        problemas = ide.conferir(_repo(_arvore(tasks=tarefas)))
        self.assertTrue(any("fantasma" in p for p in problemas), problemas)

    def test_launch_com_alvo_de_teste_inexistente_reprova(self):
        inicializacao = json.loads(json.dumps(LAUNCH))
        inicializacao["configurations"][0]["cargo"]["args"] = [
            "test",
            "--test",
            "fantasma",
            "--no-run",
        ]
        problemas = ide.conferir(_repo(_arvore(launch=inicializacao)))
        self.assertTrue(any("`--test fantasma`" in p for p in problemas), problemas)

    def test_launch_com_cwd_inexistente_reprova(self):
        inicializacao = json.loads(json.dumps(LAUNCH))
        inicializacao["configurations"][0]["cargo"]["cwd"] = "${workspaceFolder}/crates/wyd-z"
        problemas = ide.conferir(_repo(_arvore(launch=inicializacao)))
        self.assertTrue(any("cwd" in p for p in problemas), problemas)

    def test_input_de_task_sem_definicao_reprova(self):
        tarefas = json.loads(json.dumps(TASKS))
        tarefas["tasks"][1]["command"] = "make gate-fast ${input:alvo}"
        problemas = ide.conferir(_repo(_arvore(tasks=tarefas)))
        self.assertTrue(any("alvo" in p for p in problemas), problemas)


class ParseTests(unittest.TestCase):
    def test_chave_repetida_reprova(self):
        bruto = '{\n  "search.exclude": {},\n  "search.exclude": {}\n}\n'
        problemas = ide.conferir(_repo(_arvore(settings=bruto)))
        self.assertTrue(any("repetida" in p for p in problemas), problemas)

    def test_json_invalido_reprova(self):
        problemas = ide.conferir(_repo(_arvore(settings="{ nao é json }")))
        self.assertTrue(any("JSONC inválido" in p for p in problemas), problemas)
