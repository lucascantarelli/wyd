import tomllib
from pathlib import Path

import pytest
from apoio_f5 import ImagemFalsa, RelogioFalso

from wyd_automacao.adaptadores.windows.entrada import EntradaWindows, escapar_sendkeys
from wyd_automacao.adaptadores.windows.janela import JanelaWindows
from wyd_automacao.adaptadores.windows.ocr_winrt import OcrWinRt
from wyd_automacao.adaptadores.windows.processo import ProcessosWindows
from wyd_automacao.adaptadores.windows.tela_mss import TelaMss
from wyd_automacao.portas.janela import Retangulo


class BackendJanelaFalso:
    def __init__(self) -> None:
        self.chamadas: list[tuple[object, ...]] = []

    def principal(self, pid: int) -> int | None:
        self.chamadas.append(("principal", pid))
        return 77

    def existe(self, handle: int) -> bool:
        self.chamadas.append(("existe", handle))
        return handle == 77

    def focar(self, handle: int) -> None:
        self.chamadas.append(("focar", handle))

    def area_cliente(self, handle: int) -> Retangulo:
        self.chamadas.append(("area", handle))
        return Retangulo(1, 2, 800, 600)

    def fechar(self, handle: int) -> None:
        self.chamadas.append(("fechar", handle))


def test_janela_windows_delega_ao_backend() -> None:
    backend = BackendJanelaFalso()
    janela = JanelaWindows(backend=backend)
    assert janela.principal(123) == 77
    assert janela.existe(77)
    assert not janela.existe(78)
    janela.focar(77)
    assert janela.area_cliente(77) == Retangulo(1, 2, 800, 600)
    janela.fechar(77)
    assert backend.chamadas == [
        ("principal", 123),
        ("existe", 77),
        ("existe", 78),
        ("focar", 77),
        ("area", 77),
        ("fechar", 77),
    ]


class BackendEntradaFalso:
    def __init__(self) -> None:
        self.chamadas: list[tuple[object, ...]] = []

    def posicionar_cursor(self, x: int, y: int) -> None:
        self.chamadas.append(("posicionar", x, y))

    def pressionar_botao(self) -> None:
        self.chamadas.append(("down",))

    def soltar_botao(self) -> None:
        self.chamadas.append(("up",))

    def enviar_teclas(self, texto: str) -> None:
        self.chamadas.append(("teclas", texto))


def test_entrada_windows_clique_texto_e_teclas_com_tempos() -> None:
    backend = BackendEntradaFalso()
    relogio = RelogioFalso()
    entrada = EntradaWindows(backend=backend, relogio=relogio)
    entrada.clicar(10, 20)
    assert backend.chamadas == [
        ("posicionar", 10, 20),
        ("down",),
        ("up",),
    ]
    assert relogio.dormidas == [0.07, 0.11, 0.16]
    entrada.enviar_texto("a+b")
    entrada.tecla("ENTER")
    entrada.tecla("BACKSPACE", 24)
    assert backend.chamadas[3:] == [
        ("teclas", "a{+}b"),
        ("teclas", "{ENTER}"),
        ("teclas", "{BACKSPACE 24}"),
    ]
    assert relogio.dormidas == [0.07, 0.11, 0.16]


def test_escapar_sendkeys_cobre_caracteres_especiais() -> None:
    assert escapar_sendkeys("a+b") == "a{+}b"
    assert escapar_sendkeys("(x)[y]^%~") == "{(}x{)}{[}y{]} {^}{%}{~}".replace(" ", "")


class BackendTelaFalso:
    def __init__(self) -> None:
        self.chamadas: list[tuple[object, ...]] = []
        self.imagem = ImagemFalsa(100, 80)

    def monitor_principal(self) -> tuple[int, int, int, int]:
        return (0, 0, 100, 80)

    def capturar_regiao(self, x: int, y: int, largura: int, altura: int) -> ImagemFalsa:
        self.chamadas.append(("capturar", x, y, largura, altura))
        return ImagemFalsa(largura, altura)

    def salvar_png(self, imagem: ImagemFalsa, caminho: Path, escala: int) -> None:
        self.chamadas.append(("salvar", imagem, caminho, escala))


def test_tela_mss_captura_regiao_salva_e_valida() -> None:
    backend = BackendTelaFalso()
    tela = TelaMss(backend=backend)
    capturada = tela.capturar_tela()
    assert (capturada.largura, capturada.altura) == (100, 80)
    assert backend.chamadas == [("capturar", 0, 0, 100, 80)]
    tela.capturar_regiao(1, 2, 30, 40)
    assert backend.chamadas[-1] == ("capturar", 1, 2, 30, 40)
    with pytest.raises(ValueError, match="regiao de captura invalida"):
        tela.capturar_regiao(0, 0, 0, 1)
    destino = Path("saida.png")
    assert tela.salvar(capturada, destino, escala=3) == destino
    assert backend.chamadas[-1] == ("salvar", capturada, destino, 3)
    with pytest.raises(ValueError, match="escala deve ser positiva"):
        tela.salvar(capturada, destino, escala=0)


class BackendOcrFalso:
    def __init__(self) -> None:
        self.caminhos: list[Path] = []

    def reconhecer(self, caminho: Path) -> tuple[str, ...]:
        self.caminhos.append(caminho)
        return ("ID muito curto.", "Confirmar")


def test_ocr_winrt_le_linhas_do_backend() -> None:
    backend = BackendOcrFalso()
    ocr = OcrWinRt(backend=backend)
    caminho = Path("ocr.png")
    assert ocr.ler_linhas(caminho) == ("ID muito curto.", "Confirmar")
    assert backend.caminhos == [caminho]


def test_adaptadores_nao_carregam_bibliotecas_windows_ao_construir() -> None:
    entrada = EntradaWindows(backend=BackendEntradaFalso(), relogio=RelogioFalso())
    assert isinstance(entrada, EntradaWindows)
    assert isinstance(JanelaWindows(backend=BackendJanelaFalso()), JanelaWindows)
    assert isinstance(TelaMss(backend=BackendTelaFalso()), TelaMss)
    assert isinstance(OcrWinRt(backend=BackendOcrFalso()), OcrWinRt)


def test_processos_windows_inicia_executavel_ausente_falha(tmp_path: Path) -> None:
    processos = ProcessosWindows()
    with pytest.raises(FileNotFoundError):
        processos.iniciar(tmp_path / "nao-existe.exe", tmp_path)


def test_extra_windows_declara_dependencias_winrt_do_ocr() -> None:
    pyproject = Path(__file__).resolve().parents[2] / "pyproject.toml"
    dados = tomllib.loads(pyproject.read_text(encoding="utf-8"))
    extra = dados["project"]["optional-dependencies"]["windows"]
    nomes = {item.split("==", 1)[0].lower().replace(".", "-") for item in extra}
    exigidos = {
        "winrt-runtime",
        "winrt-windows-media-ocr",
        "winrt-windows-graphics-imaging",
        "winrt-windows-storage",
    }
    assert exigidos <= nomes
