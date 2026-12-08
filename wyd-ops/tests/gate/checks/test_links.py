"""Testes do domínio `links` do gate.

Fixtures em `fixtures_links.py`; a árvore temporária vem de `arvore._repo`.
"""

from __future__ import annotations

import unittest

from wyd_ops.gate.checks import (
    links,
)
from wyd_ops.gate.workspace import Workspace

from ..arvore import _repo
from ..fixtures_links import (
    NAV,
    PAGINA_COM_CABECALHO,
    PAGINA_SEM_CABECALHO,
    SITE_DIRETORIO,
    SITE_OK,
    SITE_QUEBRADO,
    SITE_RELATIVO,
)


class LinkTests(unittest.TestCase):
    def _rodar(self, dados: dict[str, str]):
        root = _repo(dados)
        site = root / "site"
        site.mkdir(exist_ok=True)
        for nome, conteudo in dados.items():
            destino = site / nome
            destino.parent.mkdir(parents=True, exist_ok=True)
            destino.write_text(conteudo, encoding="utf-8")
        redirects = root / "wyd-docs/redirects.tsv"
        redirects.parent.mkdir(parents=True, exist_ok=True)
        redirects.write_text("", encoding="utf-8")
        return links.run(Workspace(root), site)

    def test_site_sem_pagina_reprova(self):
        resultado = self._rodar({})
        self.assertFalse(resultado.ok)
        self.assertIn("0 páginas", resultado.summary)
        self.assertTrue(any("nenhuma página" in p for p in resultado.problems))

    def test_link_interno_existente_passa(self):
        resultado = self._rodar(SITE_OK)
        self.assertTrue(resultado.ok, resultado.problems)

    def test_link_interno_quebrado_falha(self):
        resultado = self._rodar(SITE_QUEBRADO)
        self.assertFalse(resultado.ok)
        self.assertTrue(any("falta.html" in p for p in resultado.problems))

    def test_link_para_diretorio_resolve_index(self):
        resultado = self._rodar(SITE_DIRETORIO)
        self.assertTrue(resultado.ok, resultado.problems)

    def test_link_com_pai_e_normalizado(self):
        resultado = self._rodar(SITE_RELATIVO)
        self.assertTrue(resultado.ok, resultado.problems)

    def test_diretorio_sem_index_falha(self):
        dados = dict(SITE_DIRETORIO)
        dados.pop("pasta/index.html")
        resultado = self._rodar(dados)
        self.assertFalse(resultado.ok)
        self.assertTrue(any("pasta" in p for p in resultado.problems))

    def test_ancora_inexistente_falha(self):
        dados = {
            "index.html": f'<html><body>{NAV}<h1>Home</h1><a href="alvo.html#sumiu">alvo</a></body></html>',
            "alvo.html": f'<html><body>{NAV}<h1>Alvo</h1><h2 id="existe">Existe</h2></body></html>',
        }
        resultado = self._rodar(dados)
        self.assertFalse(resultado.ok)
        self.assertTrue(any("âncora inexistente alvo.html#sumiu" in p for p in resultado.problems))

    def test_ancora_existente_passa(self):
        dados = {
            "index.html": f"<html><body>{NAV}<h1>Home</h1>"
            '<a href="alvo.html#existe">alvo</a><a href="#existe">própria</a>'
            '<h2 id="existe">Existe</h2></body></html>',
            "alvo.html": f'<html><body>{NAV}<h1>Alvo</h1><h2 id="existe">Existe</h2></body></html>',
        }
        resultado = self._rodar(dados)
        self.assertTrue(resultado.ok, resultado.problems)

    def test_pagina_sem_navegacao_reprova(self):
        dados = {"index.html": "<html><body><h1>Home</h1></body></html>"}
        resultado = self._rodar(dados)
        self.assertFalse(resultado.ok)
        self.assertTrue(any("sem navegação lateral" in p for p in resultado.problems))

    def test_pagina_sem_titulo_reprova(self):
        dados = {"index.html": f"<html><body>{NAV}</body></html>"}
        resultado = self._rodar(dados)
        self.assertFalse(resultado.ok)
        self.assertTrue(any("sem título" in p for p in resultado.problems))


class RedirectTests(unittest.TestCase):
    """Contrato do `redirects.tsv`: origem vira stub, destino existe e não é outro stub."""

    PAGINA = f"<html><body>{NAV}<h1>Novo</h1></body></html>"

    def _stub(self, url: str) -> str:
        return (
            f'<html><head><meta http-equiv="refresh" content="0; url={url}">'
            f'<link rel="canonical" href="{url}"></head>'
            "<body><h1>Página movida</h1></body></html>"
        )

    def _rodar(self, site: dict[str, str], redirects: str):
        root = _repo({"wyd-docs/redirects.tsv": redirects})
        raiz = root / "site"
        for nome, conteudo in site.items():
            destino = raiz / nome
            destino.parent.mkdir(parents=True, exist_ok=True)
            destino.write_text(conteudo, encoding="utf-8")
        return links.run(Workspace(root), raiz)

    def test_redirect_valido_passa(self):
        site = {
            "novo/index.html": self.PAGINA,
            "velho/index.html": self._stub("../novo/index.html"),
        }
        resultado = self._rodar(site, "velho\tnovo\n")
        self.assertTrue(resultado.ok, resultado.problems)

    def test_origem_duplicada_reprova(self):
        site = {
            "novo/index.html": self.PAGINA,
            "outro/index.html": self.PAGINA,
            "velho/index.html": self._stub("../novo/index.html"),
        }
        resultado = self._rodar(site, "velho\tnovo\nvelho\toutro\n")
        self.assertFalse(resultado.ok)
        self.assertTrue(any("origem duplicada velho" in p for p in resultado.problems))

    def test_destino_inexistente_reprova(self):
        site = {"velho/index.html": self._stub("../sumiu/index.html")}
        resultado = self._rodar(site, "velho\tsumiu\n")
        self.assertFalse(resultado.ok)
        self.assertTrue(any("destino inexistente sumiu" in p for p in resultado.problems))

    def test_origem_sem_stub_reprova(self):
        site = {"novo/index.html": self.PAGINA}
        resultado = self._rodar(site, "velho\tnovo\n")
        self.assertFalse(resultado.ok)
        self.assertTrue(any("origem sem pagina-stub velho" in p for p in resultado.problems))

    def test_origem_igual_ao_destino_reprova(self):
        site = {"novo/index.html": self.PAGINA}
        resultado = self._rodar(site, "novo\tnovo\n")
        self.assertFalse(resultado.ok)
        self.assertTrue(any("origem igual ao destino novo" in p for p in resultado.problems))

    def test_stub_apontando_para_outro_lugar_reprova(self):
        site = {
            "novo/index.html": self.PAGINA,
            "outro/index.html": self.PAGINA,
            "velho/index.html": self._stub("../outro/index.html"),
        }
        resultado = self._rodar(site, "velho\tnovo\n")
        self.assertFalse(resultado.ok)
        self.assertTrue(any("stub aponta para" in p for p in resultado.problems))

    def test_stub_sem_meta_refresh_reprova(self):
        site = {
            "novo/index.html": self.PAGINA,
            "velho/index.html": "<html><body><h1>Página movida</h1></body></html>",
        }
        resultado = self._rodar(site, "velho\tnovo\n")
        self.assertFalse(resultado.ok)
        self.assertTrue(any("stub sem meta refresh velho" in p for p in resultado.problems))

    def test_destino_que_e_outro_stub_reprova(self):
        site = {
            "novo/index.html": self.PAGINA,
            "meio/index.html": self._stub("../novo/index.html"),
            "velho/index.html": self._stub("../meio/index.html"),
        }
        resultado = self._rodar(site, "velho\tmeio\nmeio\tnovo\n")
        self.assertFalse(resultado.ok)
        self.assertTrue(any("destino e outro stub meio" in p for p in resultado.problems))


class CabecalhoTests(unittest.TestCase):
    def _rodar(self, dados: dict[str, str]):
        root = _repo(dados)
        links._WS = Workspace(root)
        return links._checar_cabecalho(root / "wyd-docs/docs")

    def test_pagina_de_sistema_com_cabecalho_passa(self):
        problemas, arquivos = self._rodar(PAGINA_COM_CABECALHO)
        self.assertEqual((problemas, arquivos), ([], 1))

    def test_pagina_de_sistema_sem_cabecalho_reprova(self):
        problemas, _ = self._rodar(PAGINA_SEM_CABECALHO)
        self.assertTrue(any("falta `> Pergunta:`" in p for p in problemas))
