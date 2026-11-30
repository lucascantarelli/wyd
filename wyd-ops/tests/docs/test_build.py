"""Testes de `docs.build`: a montagem do site, a navegação, os stubs e o comando do MkDocs.

A árvore é temporária e o `subprocess` do MkDocs é um dublê: o que se prova aqui é a montagem
(`staging`, cópia das fontes e do tema, navegação, redirects e a tradução do resultado), não o
binário do MkDocs — esse roda no `gate-docs` do CI e no `make gate`.
"""

from __future__ import annotations

import asyncio
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

from wyd_ops.config import Settings
from wyd_ops.docs import build


def _escrever(caminho: Path, texto: str) -> None:
    caminho.parent.mkdir(parents=True, exist_ok=True)
    caminho.write_text(texto, encoding="utf-8", newline="\n")


def _site(raiz: Path, paginas: dict[str, str] | None = None, redirects: str | None = None) -> Settings:
    """Árvore mínima de `wyd-docs/`: tema completo, fonte publicada e `redirects.tsv` opcional."""
    for nome in ("base.html", "estilo.css", "site.js", "mermaid.js"):
        _escrever(raiz / "wyd-docs" / "tema" / nome, f"<!-- {nome} -->\n")
    for relativo, texto in ({"index.md": "# Início\n"} if paginas is None else paginas).items():
        _escrever(raiz / "wyd-docs" / "docs" / relativo, texto)
    if redirects is not None:
        _escrever(raiz / "wyd-docs" / "redirects.tsv", redirects)
    return Settings.de(raiz)


class UrlTests(unittest.TestCase):
    """A URL publicada é derivada do caminho relativo, não digitada em cada página."""

    def test_index_e_readme_apontam_para_a_pasta(self) -> None:
        self.assertEqual(build.url_da_pagina("index.md"), "/")
        self.assertEqual(build.url_da_pagina("guia/index.md"), "/guia/")
        self.assertEqual(build.url_da_pagina("guia/README.md"), "/guia/")

    def test_pagina_usa_o_nome_em_minusculo(self) -> None:
        self.assertEqual(build.url_da_pagina("guia/Instalar.md"), "/guia/instalar/")
        self.assertEqual(build.url_da_pagina("adr/adr-0001-Nome.md"), "/adr/adr-0001-nome/")


class BonitoTests(unittest.TestCase):
    """O rótulo de pasta e de página que não tem título vem do nome do arquivo."""

    def test_troca_separadores_e_capitaliza(self) -> None:
        self.assertEqual(build._bonito("guia-do-autor"), "Guia do autor")
        self.assertEqual(build._bonito("dicionario_dados"), "Dicionario dados")
        self.assertEqual(build._bonito("golden"), "Golden")


class PaginasTests(unittest.TestCase):
    """`_paginas` lê o `# ` de cada arquivo e ignora as pastas de apoio do MkDocs."""

    def setUp(self) -> None:
        self.base = Path(self.enterContext(tempfile.TemporaryDirectory())).resolve()

    def test_usa_o_titulo_h1_e_ignora_apoio(self) -> None:
        _escrever(self.base / "index.md", "# WYD\n\nTexto.\n")
        _escrever(self.base / "guia" / "instalar.md", "# Como instalar\n")
        _escrever(self.base / "templates" / "base.md", "# Não é página\n")
        _escrever(self.base / "assets" / "exemplo.md", "# Também não\n")

        paginas = build._paginas(self.base)

        self.assertEqual(
            paginas,
            {"index.md": "WYD", "guia/instalar.md": "Como instalar"},
        )

    def test_sem_h1_usa_visao_geral_no_index_e_nome_bonito_no_resto(self) -> None:
        _escrever(self.base / "index.md", "Sem título.\n")
        _escrever(self.base / "perguntas-frequentes.md", "## Subtítulo\n")

        paginas = build._paginas(self.base)

        self.assertEqual(paginas["index.md"], "Visão geral")
        self.assertEqual(paginas["perguntas-frequentes.md"], "Perguntas frequentes")


class NavegacaoTests(unittest.TestCase):
    """A navegação é gerada da árvore de páginas, com grupo por pasta e URL vinda do caminho."""

    def setUp(self) -> None:
        self.base = Path(self.enterContext(tempfile.TemporaryDirectory())).resolve()

    def _render(self) -> tuple[int, str]:
        paginas = build.renderizar_navegacao(self.base)
        return paginas, (self.base / "templates" / "navegacao.html").read_text(encoding="utf-8")

    def test_monta_grupos_na_ordem_e_com_os_rotulos_de_pasta(self) -> None:
        _escrever(self.base / "index.md", "# Início\n")
        _escrever(self.base / "guia" / "index.md", "Sem título.\n")
        _escrever(self.base / "guia" / "instalar.md", "# Instalar\n")
        _escrever(self.base / "adr" / "adr-0001.md", "# ADR 0001\n")

        total, conteudo = self._render()

        self.assertEqual(total, 4)
        inicio = '<ul class="lista"><li><a href="{{ \'/\' | url }}">Início</a></li>'
        self.assertTrue(conteudo.startswith(inicio))
        self.assertIn("<span>Decisões (ADR)</span>", conteudo)
        self.assertIn("<a href=\"{{ '/guia/instalar/' | url }}\">Instalar</a>", conteudo)
        # O index da raiz não se repete no corpo: o primeiro item já é o "Início" fixo.
        self.assertEqual(conteudo.count("Visão geral"), 1)
        self.assertLess(conteudo.index("Decisões (ADR)"), conteudo.index("<span>Guia</span>"))
        self.assertLess(conteudo.index("Visão geral"), conteudo.index(">Instalar<"))

    def test_escapa_html_do_titulo(self) -> None:
        _escrever(self.base / "fio.md", "# Fio & Nós <b>\n")

        _, conteudo = self._render()

        self.assertIn("Fio &amp; Nós &lt;b&gt;", conteudo)
        self.assertNotIn("<b>", conteudo)

    def test_sem_paginas_publica_so_o_inicio(self) -> None:
        total, conteudo = self._render()

        self.assertEqual(total, 0)
        self.assertEqual(
            conteudo,
            '<ul class="lista"><li><a href="{{ \'/\' | url }}">Início</a></li></ul>\n',
        )


class RedirectsTests(unittest.TestCase):
    """`redirects.tsv` é `origem<TAB>destino`, com comentário de `#` e caminho relativo ao site."""

    def setUp(self) -> None:
        self.raiz = Path(self.enterContext(tempfile.TemporaryDirectory())).resolve()
        self.arquivo = self.raiz / "redirects.tsv"

    def test_arquivo_ausente_nao_tem_redirect(self) -> None:
        self.assertEqual(build._redirects(self.arquivo), [])

    def test_ignora_comentario_e_linha_vazia(self) -> None:
        _escrever(self.arquivo, "# origem<TAB>destino\n\n/velho/pagina.md\t/novo/pagina.md\n")

        self.assertEqual(build._redirects(self.arquivo), [("velho/pagina", "novo/pagina")])

    def test_reprova_linha_sem_dois_campos(self) -> None:
        _escrever(self.arquivo, "velho\tnovo\nso-um-campo\n")

        with self.assertRaisesRegex(ValueError, r"redirects\.tsv:2: esperado origem<TAB>destino"):
            build._redirects(self.arquivo)

    def test_reprova_caminho_que_sai_do_site(self) -> None:
        for linha in ("../fora\tnovo\n", "velho\tnovo/../fora\n", "/\tnovo\n"):
            _escrever(self.arquivo, linha)
            with self.subTest(linha=linha), self.assertRaisesRegex(ValueError, r"redirects\.tsv:1: caminho"):
                build._redirects(self.arquivo)


class StubsTests(unittest.TestCase):
    """Cada redirect vira uma página-stub com `meta refresh` e `canonical` relativos."""

    def setUp(self) -> None:
        self.base = Path(self.enterContext(tempfile.TemporaryDirectory())).resolve()

    def test_escreve_meta_refresh_relativo(self) -> None:
        _escrever(self.base / "novo" / "index.md", "# Novo\n")

        total = build.criar_stubs(self.base, [("velho/pagina", "novo")])

        stub = (self.base / "velho" / "pagina.md").read_text(encoding="utf-8")
        self.assertEqual(total, 1)
        self.assertIn('<meta http-equiv="refresh" content="0; url=../../novo/index.html">', stub)
        self.assertIn('<link rel="canonical" href="../../novo/index.html">', stub)
        self.assertIn("[ir para o novo endereço](../../novo/index.html)", stub)

    def test_reprova_colisao_com_pagina_existente(self) -> None:
        _escrever(self.base / "velho.md", "# Página viva\n")

        with self.assertRaisesRegex(ValueError, r"velho colide com página existente"):
            build.criar_stubs(self.base, [("velho", "novo")])


class ComandoTests(unittest.TestCase):
    """O comando usa o `mkdocs` do ambiente e cai para `python -m mkdocs` quando ele falta."""

    def setUp(self) -> None:
        self.raiz = Path(self.enterContext(tempfile.TemporaryDirectory())).resolve()
        self.settings = _site(self.raiz)

    def test_usa_o_executavel_do_path(self) -> None:
        with mock.patch.object(shutil, "which", return_value="/usr/local/bin/mkdocs"):
            comando = build._comando_mkdocs(self.settings)

        self.assertEqual(comando[0], "/usr/local/bin/mkdocs")
        self.assertEqual(
            comando[1:],
            ["build", "--dir", str(self.settings.staging), "--output", str(self.settings.site)],
        )

    def test_cai_para_o_modulo_quando_o_executavel_falta(self) -> None:
        with mock.patch.object(shutil, "which", return_value=None):
            comando = build._comando_mkdocs(self.settings)

        self.assertEqual(comando[:3], [sys.executable, "-m", "mkdocs"])


class MontarTests(unittest.TestCase):
    """`montar` copia as fontes e o tema, gera navegação e stubs e traduz o resultado do MkDocs."""

    def setUp(self) -> None:
        self.raiz = Path(self.enterContext(tempfile.TemporaryDirectory())).resolve()

    def _montar(self, settings: Settings, processo: SimpleNamespace | None = None) -> build.BuildResult:
        resultado = processo or SimpleNamespace(returncode=0, stdout="", stderr="")
        with mock.patch.object(subprocess, "run", return_value=resultado) as executado:
            self.executado = executado
            return build.montar(settings)

    def test_reprova_fonte_ausente(self) -> None:
        settings = _site(self.raiz)
        shutil.rmtree(settings.content)

        resultado = self._montar(settings)

        self.assertFalse(resultado.ok)
        self.assertIn("montagem falhou: fonte publicada ausente", resultado.summary)
        self.assertEqual(resultado.problems, [f"fonte publicada ausente: {settings.content}"])
        self.assertFalse(self.executado.called)

    def test_reprova_tema_ausente(self) -> None:
        settings = _site(self.raiz)
        shutil.rmtree(settings.docs / "tema")

        resultado = self._montar(settings)

        self.assertFalse(resultado.ok)
        self.assertIn("montagem falhou: tema ausente", resultado.summary)
        self.assertFalse(self.executado.called)

    def test_copia_fonte_e_tema_ignorando_cache(self) -> None:
        settings = _site(
            self.raiz,
            {
                "index.md": "# Início\n",
                "guia/instalar.md": "# Instalar\n",
                "guia/__pycache__/resto.pyc": "",
                "guia/velho.pyc": "",
            },
        )

        resultado = self._montar(settings)

        self.assertTrue(resultado.ok, resultado.problems)
        self.assertEqual((resultado.pages, resultado.redirects), (2, 0))
        self.assertEqual(resultado.summary, "2 páginas montadas")
        staging = settings.staging
        self.assertTrue((staging / "index.md").is_file())
        self.assertTrue((staging / "guia" / "instalar.md").is_file())
        self.assertTrue((staging / "templates" / "base.html").is_file())
        self.assertTrue((staging / "templates" / "navegacao.html").is_file())
        self.assertTrue((staging / "assets" / "estilo.css").is_file())
        self.assertFalse((staging / "guia" / "__pycache__").exists())
        self.assertFalse((staging / "guia" / "velho.pyc").exists())
        self.assertEqual(self.executado.call_args.kwargs["cwd"], settings.docs)

    def test_limpa_o_staging_anterior(self) -> None:
        settings = _site(self.raiz)
        _escrever(settings.staging / "resto-da-montagem.md", "# Antigo\n")

        resultado = self._montar(settings)

        self.assertTrue(resultado.ok, resultado.problems)
        self.assertFalse((settings.staging / "resto-da-montagem.md").exists())

    def test_cria_stub_e_resume_os_redirects(self) -> None:
        settings = _site(self.raiz, {"novo/index.md": "# Novo\n"}, redirects="velho\tnovo\n")

        resultado = self._montar(settings)

        self.assertTrue(resultado.ok, resultado.problems)
        self.assertEqual((resultado.pages, resultado.redirects), (1, 1))
        self.assertEqual(resultado.summary, "1 páginas montadas, 1 redirect(s)")
        self.assertTrue((settings.staging / "velho.md").is_file())

    def test_reprova_mkdocs_com_o_detalhe(self) -> None:
        settings = _site(self.raiz)

        processo = SimpleNamespace(returncode=1, stdout="", stderr="  erro do build\n")

        resultado = self._montar(settings, processo)

        self.assertFalse(resultado.ok)
        self.assertEqual(resultado.summary, "MkDocs reprovou o build")
        self.assertEqual(resultado.problems, ["erro do build"])
        self.assertEqual(resultado.pages, 1)

    def test_traduz_a_limitacao_de_posixpath(self) -> None:
        settings = _site(self.raiz)
        detalhe = "TypeError: expected PosixPath, got WindowsPath\n"

        resultado = self._montar(settings, SimpleNamespace(returncode=1, stdout="", stderr=detalhe))

        self.assertFalse(resultado.ok)
        self.assertEqual(resultado.summary, "MkDocs 2.0 exige Linux/container (PosixPath); use `make gate`")
        self.assertEqual(resultado.problems, [detalhe.strip()])

    def test_reprova_sem_mkdocs_instalado(self) -> None:
        settings = _site(self.raiz)

        with mock.patch.object(subprocess, "run", side_effect=FileNotFoundError):
            resultado = build.montar(settings)

        self.assertFalse(resultado.ok)
        self.assertEqual(resultado.summary, "MkDocs não encontrado")
        self.assertEqual(resultado.pages, 1)
        self.assertIn("uv sync", resultado.problems[0])

    def test_async_devolve_o_mesmo_resultado(self) -> None:
        settings = _site(self.raiz)

        with mock.patch.object(
            subprocess, "run", return_value=SimpleNamespace(returncode=0, stdout="", stderr="")
        ):
            resultado = asyncio.run(build.montar_async(settings))

        self.assertTrue(resultado.ok, resultado.problems)
        self.assertEqual(resultado.summary, "1 páginas montadas")
