import re
from pathlib import Path

from wyd_automacao.dominio.coordenadas import (
    C_AREA_SENHA_ALTURA,
    C_AREA_SENHA_LARGURA,
    C_AREA_SENHA_X,
    C_AREA_SENHA_Y,
    C_CAMPO_ID,
    C_CAMPO_SENHA,
    C_CANAL_1,
    C_CONECTAR_SELECAO,
    C_GRUPO_WYD,
    C_LAUNCHER_JOGAR,
    C_LOGIN,
    C_PIN_CONFIRMAR,
    C_PIN_LIMITE_Y,
    C_PIN_TECLADO_ALTURA,
    C_PIN_TECLADO_LARGURA,
    C_PIN_TECLADO_X,
    C_PIN_TECLADO_Y,
)
from wyd_automacao.dominio.ocr import REGIOES_OCR
from wyd_automacao.dominio.pin_tela import GLIFOS_PIN
from wyd_automacao.dominio.teleporte import (
    PONTOS_NAVEGACAO_FINOS,
    PONTOS_NAVEGACAO_GROSSEIROS,
)

RAIZ = Path(__file__).resolve().parents[2]
LEGADO_COMUM = RAIZ / "client" / "comum" / "wyd-comum.ps1"
LEGADO_DOIS = RAIZ / "client" / "comum" / "wyd-dois-clientes.ps1"
LEGADO_FLUXO = RAIZ / "client" / "login" / "fluxo-login.ps1"
LEGADO_LOGIN = RAIZ / "client" / "login" / "testes-login.ps1"


def _corpo_funcao(texto: str, nome: str) -> str:
    inicio = texto.index(f"function {nome} {{")
    proximo = texto.find("\nfunction ", inicio + 1)
    return texto[inicio:] if proximo < 0 else texto[inicio:proximo]


def _regiao_do_achado(achado: re.Match[str]) -> tuple[int, int, int, int, tuple[int, ...]]:
    escalas = tuple(int(item.strip()) for item in achado.group(5).split(","))
    return (
        int(achado.group(1)),
        int(achado.group(2)),
        int(achado.group(3)),
        int(achado.group(4)),
        escalas,
    )


def _regiao_legada(corpo: str, nome_funcao: str) -> tuple[int, int, int, int, tuple[int, ...]]:
    achado = re.search(
        rf"function {nome_funcao}.*?-X (\d+) -Y (\d+) -W (\d+) -H (\d+) -Escalas @\(([\d, ]+)\)",
        corpo,
        re.S,
    )
    assert achado is not None, nome_funcao
    return _regiao_do_achado(achado)


def _regiao_legada_por_rotulo(
    texto: str, rotulo: str
) -> tuple[int, int, int, int, tuple[int, ...]]:
    achado = re.search(
        rf"-X (\d+) -Y (\d+) -W (\d+) -H (\d+) -Escalas @\(([\d, ]+)\)"
        rf"[^\n]*-Nome '{re.escape(rotulo)}'",
        texto,
    )
    assert achado is not None, rotulo
    return _regiao_do_achado(achado)


def test_glifos_pin_python_conferem_com_legado() -> None:
    texto = LEGADO_COMUM.read_text(encoding="utf-8")
    bloco = re.search(r"\$script:WydGlifosPin = @\{(.*?)\n\}", texto, re.S)
    assert bloco is not None
    legado = dict(re.findall(r"'([#./]+)'\s*=\s*'(\d)'", bloco.group(1)))
    assert len(legado) == 10
    assert legado == dict(GLIFOS_PIN)


def test_regioes_ocr_python_conferem_com_legado() -> None:
    texto = LEGADO_COMUM.read_text(encoding="utf-8")
    for nome_python, nome_funcao in (
        ("mensagem", "Read-WydMensagemOverlay"),
        ("dialogo", "Read-WydDialogo"),
        ("lista_servidores", "Read-WydListaServidores"),
        ("campo_id", "Read-WydCampoId"),
    ):
        corpo = _corpo_funcao(texto, nome_funcao)
        regiao = REGIOES_OCR[nome_python]
        assert (
            regiao.x,
            regiao.y,
            regiao.largura,
            regiao.altura,
            regiao.escalas,
        ) == _regiao_legada(corpo, nome_funcao)

    login = LEGADO_LOGIN.read_text(encoding="utf-8")
    for nome_python, rotulo in (
        ("painel_personagem", "painel-personagem"),
        ("botao_conectar", "botao-conectar"),
        ("botao_voltar", "botao-voltar"),
        ("painel_classe", "painel-novo-personagem"),
        ("tela", "apos-excluir"),
        ("dialogo_exclusao", "excluir-senha"),
    ):
        regiao = REGIOES_OCR[nome_python]
        assert (
            regiao.x,
            regiao.y,
            regiao.largura,
            regiao.altura,
            regiao.escalas,
        ) == _regiao_legada_por_rotulo(login, rotulo)


def test_coordenadas_do_launcher_e_selecao_conferem_com_legado() -> None:
    texto = LEGADO_COMUM.read_text(encoding="utf-8")
    abrir = _corpo_funcao(texto, "Open-WydJogo")
    primeiro_clique = re.search(
        r"Invoke-WydCliqueCliente -Processo \$Launcher -X (\d+) -Y (\d+)", abrir
    )
    assert primeiro_clique is not None
    assert (int(primeiro_clique.group(1)), int(primeiro_clique.group(2))) == C_LAUNCHER_JOGAR

    selecao = _corpo_funcao(texto, "Enter-WydSelecaoServidor")
    cliques = [
        (int(x), int(y))
        for x, y in re.findall(
            r"Invoke-WydCliqueCliente -Processo \$Wyd -X (\d+) -Y (\d+)", selecao
        )
    ]
    assert cliques == [C_GRUPO_WYD, C_CANAL_1, C_CONECTAR_SELECAO]


def test_coordenadas_e_areas_do_login_e_pin_conferem_com_legado() -> None:
    texto = LEGADO_COMUM.read_text(encoding="utf-8")
    login = _corpo_funcao(texto, "Send-WydLogin")
    campos = [
        (int(x), int(y))
        for x, y in re.findall(r"Clear-WydCampo -Processo \$Wyd -X (\d+) -Y (\d+)", login)
    ]
    assert campos == [C_CAMPO_ID, C_CAMPO_SENHA]
    clique_login = re.search(r"Invoke-WydCliqueCliente -Processo \$Wyd -X (\d+) -Y (\d+)", login)
    assert clique_login is not None
    assert (int(clique_login.group(1)), int(clique_login.group(2))) == C_LOGIN

    asteriscos = _corpo_funcao(texto, "Get-WydContagemAsteriscos")
    area_senha = re.search(
        r"\$x0 = \$area\.X \+ (\d+); \$y0 = \$area\.Y \+ (\d+); \$w = (\d+); \$h = (\d+)",
        asteriscos,
    )
    assert area_senha is not None
    assert tuple(int(grupo) for grupo in area_senha.groups()) == (
        C_AREA_SENHA_X,
        C_AREA_SENHA_Y,
        C_AREA_SENHA_LARGURA,
        C_AREA_SENHA_ALTURA,
    )

    teclado = _corpo_funcao(texto, "Read-WydTecladoPin")
    tamanho = re.search(r"\$x0 = \$X; \$y0 = \$Y; \$w = (\d+); \$h = (\d+)", teclado)
    assert tamanho is not None
    assert tuple(int(grupo) for grupo in tamanho.groups()) == (
        C_PIN_TECLADO_LARGURA,
        C_PIN_TECLADO_ALTURA,
    )

    layout = _corpo_funcao(texto, "Read-WydLayoutPin")
    origem = re.search(r"\$x0 = \$area\.X \+ (\d+)\s+\$y0 = \$area\.Y \+ (\d+)", layout)
    limite = re.search(r"\$limiteY = \$area\.Y \+ (\d+)", layout)
    assert origem is not None
    assert limite is not None
    assert (int(origem.group(1)), int(origem.group(2))) == (
        C_PIN_TECLADO_X,
        C_PIN_TECLADO_Y,
    )
    assert int(limite.group(1)) == C_PIN_LIMITE_Y

    fluxo = LEGADO_FLUXO.read_text(encoding="utf-8")
    assert (
        f"Invoke-WydCliqueCliente -Processo $wyd -X {C_PIN_CONFIRMAR[0]} -Y {C_PIN_CONFIRMAR[1]}"
    ) in fluxo


def test_pontos_de_navegacao_do_teleporte_conferem_com_legado() -> None:
    texto = LEGADO_DOIS.read_text(encoding="utf-8")
    corpo = _corpo_funcao(texto, "Invoke-NavegarAteVis")
    for nome_variavel, pontos in (
        ("coarse", PONTOS_NAVEGACAO_GROSSEIROS),
        ("fine", PONTOS_NAVEGACAO_FINOS),
    ):
        achado = re.search(rf"\${nome_variavel} = @\((.*?)\)", corpo)
        assert achado is not None, nome_variavel
        legado = tuple((int(x), int(y)) for x, y in re.findall(r"'(\d+),(\d+)'", achado.group(1)))
        assert legado == pontos
