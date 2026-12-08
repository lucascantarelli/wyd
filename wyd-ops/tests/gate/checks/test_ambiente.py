"""Testes do check de ambiente (`checks/ambiente.py`).

Cada caso parte da árvore mínima que passa — modelo na raiz, README documentando a chave e
um consumidor real — e introduz **um** defeito por vez: nome lido pelo código e ausente do
modelo, chave do modelo fora do README, chave que ninguém lê e modelo duplicado em
subpasta. Sem o caso feliz, os demais só provariam que o check reclama de alguma coisa.
"""

from __future__ import annotations

import unittest

from wyd_ops.gate.checks import ambiente

from ..arvore import _repo

MODELO = """\
# Modelo versionado; segredo nunca aqui.
DATABASE_URL=
# Bind do gateway.
WYD_GATEWAY_BIND=127.0.0.1:7600
"""

README = """\
# WYD

| Variável | Dono |
|---|---|
| `DATABASE_URL` | portal |
| `WYD_GATEWAY_BIND` | admin |
"""

RUST = """\
fn main() {
    let _ = std::env::var("WYD_GATEWAY_BIND");
}
"""

TS = """\
export const url = process.env.DATABASE_URL;
"""


def _arvore(
    *,
    modelo: str | None = None,
    readme: str | None = None,
    rust: str | None = None,
    extra: dict[str, str] | None = None,
) -> dict[str, str]:
    dados = {
        "planejamento-0.1.0/.gitkeep": "",
        ".env.example": MODELO if modelo is None else modelo,
        "README.md": README if readme is None else readme,
        "crates/wyd-admin/src/main.rs": RUST if rust is None else rust,
        "wyd-portal/src/bff/env.ts": TS,
    }
    dados.update(extra or {})
    return dados


class AmbienteSadiaTests(unittest.TestCase):
    def test_arvore_minima_passa(self):
        self.assertEqual(ambiente.conferir(_repo(_arvore())), [])

    def test_modelo_sem_variavel_passa(self):
        dados = _arvore(
            modelo="# vazio por enquanto\n",
            rust="fn main() {}\n",
            extra={"wyd-portal/src/bff/env.ts": "export const x = 1;\n"},
        )
        self.assertEqual(ambiente.conferir(_repo(dados)), [])


class ModeloTests(unittest.TestCase):
    def test_chave_duplicada_reprova(self):
        modelo = MODELO + "WYD_GATEWAY_BIND=127.0.0.1:7600\n"
        problemas = ambiente.conferir(_repo(_arvore(modelo=modelo)))
        self.assertTrue(any("chave repetida: WYD_GATEWAY_BIND" in p for p in problemas), problemas)

    def test_nome_minusculo_reprova(self):
        modelo = MODELO + "wyd_minuscula=1\n"
        problemas = ambiente.conferir(_repo(_arvore(modelo=modelo)))
        self.assertTrue(any("fora do padrão maiúsculo" in p for p in problemas), problemas)

    def test_linha_fora_do_formato_reprova(self):
        modelo = MODELO + "WYD_SEM_VALOR\n"
        problemas = ambiente.conferir(_repo(_arvore(modelo=modelo)))
        self.assertTrue(any("fora do formato NOME=valor" in p for p in problemas), problemas)

    def test_modelo_ausente_e_falha_fatal(self):
        dados = _arvore()
        del dados[".env.example"]
        with self.assertRaises(ambiente.Erro):
            ambiente.conferir(_repo(dados))


class CoberturaTests(unittest.TestCase):
    def test_variavel_lida_e_ausente_do_modelo_reprova(self):
        rust = """\
fn main() {
    let _ = std::env::var("WYD_SERVER_HEALTH_BIND");
}
"""
        problemas = ambiente.conferir(_repo(_arvore(rust=rust)))
        self.assertTrue(any("falta `WYD_SERVER_HEALTH_BIND`" in p for p in problemas), problemas)

    def test_constante_de_variavel_conta_como_leitura(self):
        rust = """\
const DSN_ENV: &str = "WYD_DB_URL_GAME";

fn main() {
    let _ = std::env::var(DSN_ENV);
}
"""
        problemas = ambiente.conferir(_repo(_arvore(rust=rust)))
        self.assertTrue(any("falta `WYD_DB_URL_GAME`" in p for p in problemas), problemas)

    def test_variavel_lida_do_portal_tambem_e_exigida(self):
        ts = """\
export const tok = process.env.MARKET_JOB_TOKEN;
export const url = process.env.DATABASE_URL;
"""
        problemas = ambiente.conferir(_repo(_arvore(extra={"wyd-portal/src/a.ts": ts})))
        self.assertTrue(any("falta `MARKET_JOB_TOKEN`" in p for p in problemas), problemas)

    def test_chave_fora_do_readme_reprova(self):
        readme = "| `WYD_GATEWAY_BIND` | admin |\n"
        problemas = ambiente.conferir(_repo(_arvore(readme=readme)))
        self.assertTrue(
            any("`DATABASE_URL` do .env.example não está documentada" in p for p in problemas),
            problemas,
        )

    def test_chave_que_ninguem_le_reprova(self):
        modelo = MODELO + "WYD_ORFA=1\n"
        problemas = ambiente.conferir(_repo(_arvore(modelo=modelo)))
        self.assertTrue(
            any("`WYD_ORFA` não é lida por código, Compose nem workflow" in p for p in problemas),
            problemas,
        )

    def test_modelo_duplicado_em_subpasta_reprova(self):
        extra = {"wyd-portal/.env.example": "DATABASE_URL=\n"}
        problemas = ambiente.conferir(_repo(_arvore(extra=extra)))
        self.assertTrue(any("modelo duplicado" in p for p in problemas), problemas)


class RunTests(unittest.TestCase):
    def test_run_exige_planejamento(self):
        pasta = _repo({".env.example": MODELO})
        from wyd_ops.gate.workspace import Workspace

        resultado = ambiente.run(Workspace(pasta))
        self.assertFalse(resultado.ok)
        self.assertIn("planejamento-0.1.0", resultado.summary)

    def test_run_verde_resume_contagem(self):
        from wyd_ops.gate.workspace import Workspace

        resultado = ambiente.run(Workspace(_repo(_arvore())))
        self.assertTrue(resultado.ok, resultado.problems)
        self.assertIn("2 variável(is)", resultado.summary)
