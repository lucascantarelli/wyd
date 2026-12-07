"""Testes de `docs.build`: preparação da área de trabalho, stubs, comando e publicação.

A árvore é temporária e o `subprocess` do Zensical é um dublê: o que se prova aqui é a montagem
(`.build` com a fonte, o `zensical.toml` e os stubs de redirect), a tradução do resultado e a troca
de `site/`, não o binário do Zensical — esse roda no `gate-docs` do CI e no `make gate`.
"""

from __future__ import annotations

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
    """Árvore mínima de `wyd-docs/`: configuração, fonte publicada e `redirects.tsv` opcional."""
    _escrever(raiz / "wyd-docs" / "zensical.toml", '[project]\nsite_name = "Teste"\n')
    for relativo, texto in ({"index.md": "# Início\n"} if paginas is None else paginas).items():
        _escrever(raiz / "wyd-docs" / "docs" / relativo, texto)
    if redirects is not None:
        _escrever(raiz / "wyd-docs" / "redirects.tsv", redirects)
    return Settings.de(raiz)


class PaginasTests(unittest.TestCase):
    """`_paginas` conta Markdown da fonte e ignora a pasta de apoio `assets/`."""

    def setUp(self) -> None:
        self.base = Path(self.enterContext(tempfile.TemporaryDirectory())).resolve()

    def test_conta_paginas_e_ignora_apoio(self) -> None:
        _escrever(self.base / "index.md", "# WYD\n")
        _escrever(self.base / "guia" / "instalar.md", "# Como instalar\n")
        _escrever(self.base / "assets" / "exemplo.md", "# Não é página\n")

        self.assertEqual(build._paginas(self.base), 2)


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
    """O comando usa o `zensical` do ambiente e cai para `python -m zensical` quando ele falta."""

    def test_usa_o_executavel_do_path(self) -> None:
        with mock.patch.object(shutil, "which", return_value="/usr/local/bin/zensical"):
            comando = build._comando_zensical()

        self.assertEqual(comando, ["/usr/local/bin/zensical", "build"])

    def test_cai_para_o_modulo_quando_o_executavel_falta(self) -> None:
        with mock.patch.object(shutil, "which", return_value=None):
            comando = build._comando_zensical()

        self.assertEqual(comando, [sys.executable, "-m", "zensical", "build"])


class MontarTests(unittest.TestCase):
    """`montar` prepara `.build`, roda o Zensical e publica em `site/`."""

    def setUp(self) -> None:
        self.raiz = Path(self.enterContext(tempfile.TemporaryDirectory())).resolve()

    def _montar(self, settings: Settings, processo: SimpleNamespace | None = None) -> build.BuildResult:
        resultado = processo or SimpleNamespace(returncode=0, stdout="", stderr="")

        # A saída nasce no momento da chamada: `_preparar` limpa `.build` antes de rodar o build.
        def executar(*_args, **_kwargs):
            if resultado.returncode == 0:
                self._criar_saida(settings)
            return resultado

        with mock.patch.object(subprocess, "run", side_effect=executar) as executado:
            self.executado = executado
            return build.montar(settings)

    def _criar_saida(self, settings: Settings) -> None:
        _escrever(settings.build / "site" / "index.html", "<html><body>ok</body></html>")

    def test_reprova_fonte_ausente(self) -> None:
        settings = _site(self.raiz)
        shutil.rmtree(settings.content)

        resultado = self._montar(settings)

        self.assertFalse(resultado.ok)
        self.assertIn("montagem falhou: fonte publicada ausente", resultado.summary)
        self.assertEqual(resultado.problems, [f"fonte publicada ausente: {settings.content}"])
        self.assertFalse(self.executado.called)

    def test_reprova_configuracao_ausente(self) -> None:
        settings = _site(self.raiz)
        settings.config.unlink()

        resultado = self._montar(settings)

        self.assertFalse(resultado.ok)
        self.assertIn("montagem falhou: configuração ausente", resultado.summary)
        self.assertFalse(self.executado.called)

    def test_copia_fonte_e_configuracao_ignorando_cache(self) -> None:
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
        self.assertTrue((settings.build / "zensical.toml").is_file())
        self.assertFalse((staging / "guia" / "__pycache__").exists())
        self.assertFalse((staging / "guia" / "velho.pyc").exists())

    def test_roda_o_zensical_na_area_de_trabalho(self) -> None:
        settings = _site(self.raiz)

        self._montar(settings)

        self.assertEqual(self.executado.call_args.kwargs["cwd"], settings.build)

    def test_publica_a_saida_em_site(self) -> None:
        settings = _site(self.raiz)
        _escrever(settings.site / "antigo.html", "velho")

        resultado = self._montar(settings)

        self.assertTrue(resultado.ok, resultado.problems)
        self.assertTrue((settings.site / "index.html").is_file())
        self.assertFalse((settings.site / "antigo.html").exists())

    def test_publica_por_sobrescrita_sem_apagar_o_site(self) -> None:
        # No Windows, apagar `site/` com um servidor de prévia aberto falha: a pasta está em uso.
        settings = _site(self.raiz)
        _escrever(settings.site / "index.html", "versão anterior")

        with mock.patch.object(shutil, "rmtree", wraps=shutil.rmtree) as rmtree:
            resultado = self._montar(settings)

        self.assertTrue(resultado.ok, resultado.problems)
        removidos = [Path(chamada.args[0]) for chamada in rmtree.call_args_list]
        self.assertNotIn(settings.site, removidos)
        self.assertIn("ok", (settings.site / "index.html").read_text(encoding="utf-8"))

    def test_remove_so_o_arquivo_que_sobrou(self) -> None:
        settings = _site(self.raiz)
        _escrever(settings.site / "antiga" / "pagina.html", "página removida")
        _escrever(settings.site / "index.html", "página mantida")

        resultado = self._montar(settings)

        self.assertTrue(resultado.ok, resultado.problems)
        self.assertFalse((settings.site / "antiga" / "pagina.html").exists())
        self.assertIn("ok", (settings.site / "index.html").read_text(encoding="utf-8"))

    def test_arquivo_em_uso_nao_derruba_a_publicacao(self) -> None:
        settings = _site(self.raiz)
        preso = settings.site / "antigo.html"
        _escrever(preso, "aberto por outro processo")
        desvincular = Path.unlink

        def unlink(arquivo: Path, *args, **kwargs) -> None:
            if arquivo == preso:
                raise PermissionError(32, "em uso", str(arquivo))
            desvincular(arquivo, *args, **kwargs)

        with mock.patch.object(Path, "unlink", unlink):
            resultado = self._montar(settings)

        self.assertTrue(resultado.ok, resultado.problems)
        self.assertEqual(resultado.summary, "1 páginas montadas; 1 arquivo(s) antigo(s) em uso")
        self.assertTrue(preso.is_file())
        self.assertTrue((settings.site / "index.html").is_file())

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

    def test_reprova_build_com_o_detalhe(self) -> None:
        settings = _site(self.raiz)

        processo = SimpleNamespace(returncode=1, stdout="", stderr="  erro do build\n")

        resultado = self._montar(settings, processo)

        self.assertFalse(resultado.ok)
        self.assertEqual(resultado.summary, "Zensical reprovou o build")
        self.assertEqual(resultado.problems, ["erro do build"])
        self.assertEqual(resultado.pages, 1)
        self.assertFalse(settings.site.exists())

    def test_reprova_sem_zensical_instalado(self) -> None:
        settings = _site(self.raiz)

        with mock.patch.object(subprocess, "run", side_effect=FileNotFoundError):
            resultado = build.montar(settings)

        self.assertFalse(resultado.ok)
        self.assertEqual(resultado.summary, "Zensical não encontrado")
        self.assertEqual(resultado.pages, 1)
        self.assertIn("uv sync", resultado.problems[0])
