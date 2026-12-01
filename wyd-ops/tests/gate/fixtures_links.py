"""Fixtures do domínio `links` do gate.

Cada dicionário é `caminho relativo -> conteúdo`: `arvore._repo` monta a árvore
em diretório temporário e nenhuma fixture depende do repositório real. Espelha
`wyd_ops/gate/checks/links.py`.
"""

SITE_OK = {
    "index.html": """<html><body><aside class="barra"></aside><h1>Home</h1>
<a href="alvo.html">alvo</a></body></html>""",
    "alvo.html": """<html><body><aside class="barra"></aside><h1>Alvo</h1></body></html>""",
}


SITE_QUEBRADO = {
    **SITE_OK,
    "index.html": """<html><body><aside class="barra"></aside><h1>Home</h1>
<a href="falta.html">quebrado</a></body></html>""",
}


SITE_DIRETORIO = {
    "index.html": """<html><body><aside class="barra"></aside><h1>Home</h1>
<a href="pasta/">pasta</a></body></html>""",
    "pasta/index.html": """<html><body><aside class="barra"></aside><h1>Pasta</h1></body></html>""",
}


SITE_RELATIVO = {
    "index.html": """<html><body><aside class="barra"></aside><h1>Home</h1>
<a href="sub/pagina.html">sub</a></body></html>""",
    "alvo.html": """<html><body><aside class="barra"></aside><h1>Alvo</h1></body></html>""",
    "sub/pagina.html": """<html><body><aside class="barra"></aside><h1>Sub</h1>
<a href="../alvo.html">alvo</a></body></html>""",
}


SINTAXE_1X_CITADA = {
    "wyd-docs/docs/sistemas/wyd-teste/pagina.md": """# Página

O bloco `!!! nota` é citado como exemplo.
""",
}


SINTAXE_1X_USADA = {
    "wyd-docs/docs/sistemas/wyd-teste/pagina.md": """# Página

!!! nota

Conteúdo.
""",
}


def site_repetido(paginas: int) -> dict[str, str]:
    """Site válido com N páginas e link cruzado; volume força o parse em processos."""
    return {
        f"p{indice:02d}.html": (
            '<html><body><aside class="barra"></aside>'
            f"<h1>Página {indice}</h1>"
            f'<a href="p{(indice + 1) % paginas:02d}.html">próxima</a>'
            "</body></html>"
        )
        for indice in range(paginas)
    }


def site_com_falhas(paginas: int) -> dict[str, str]:
    """Site com N páginas, cada uma com link quebrado e duas âncoras inexistentes.

    O volume (`>= 32`) força o caminho paralelo quando há `fork`; o link remoto aponta
    para uma página que também está no lote, então o alvo já foi analisado e a ordem dos
    problemas não depende de análise sob demanda.
    """
    return {
        f"p{indice:02d}.html": (
            '<html><body><aside class="barra"></aside>'
            f"<h1>Página {indice}</h1>"
            f'<a href="falta-{indice:02d}.html">quebrado</a>'
            '<a href="#nao-existe">âncora local</a>'
            f'<a href="p{(indice + 1) % paginas:02d}.html#sumiu">âncora remota</a>'
            "</body></html>"
        )
        for indice in range(paginas)
    }
