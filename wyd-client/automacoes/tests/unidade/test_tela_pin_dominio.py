from apoio_f5 import ImagemFalsa

from wyd_automacao.dominio.pin_tela import contar_asteriscos, ler_teclado_pin
from wyd_automacao.dominio.tela import (
    diferenca_cena,
    luminancia,
    metricas_cena,
    pixel_aceso,
    pixel_portal_claro,
)


def test_metricas_cena_e_diferenca_reproduzem_amostragem() -> None:
    escura = ImagemFalsa(50, 40, (10, 10, 10))
    metricas = metricas_cena(escura)
    assert metricas.media == 30.0
    assert metricas.escuro == 1.0
    assert metricas.cores == 1

    clara = ImagemFalsa(50, 40, (100, 100, 100))
    metricas_clara = metricas_cena(clara)
    assert metricas_clara.media == 300.0
    assert metricas_clara.escuro == 0.0
    assert diferenca_cena(escura, clara) == 1.0
    assert diferenca_cena(escura, escura) == 0.0
    assert diferenca_cena(ImagemFalsa(0, 0), escura) == 0.0


def test_diferenca_cena_ignora_mudanca_pequena() -> None:
    antes = ImagemFalsa(50, 40, (100, 100, 100))
    depois = ImagemFalsa(50, 40, (110, 100, 100))
    assert diferenca_cena(antes, depois) == 0.0


def test_metricas_e_diferenca_arredondam_passo_e_cor_como_legado() -> None:
    cores = ImagemFalsa(50, 40)
    for x in range(50):
        for y in range(40):
            cores.definir(x, y, (17 if (x + y) % 2 == 0 else 10, 0, 0))
    assert metricas_cena(cores).cores == 2

    antes = ImagemFalsa(780, 40)
    depois = ImagemFalsa(780, 40)
    for y in range(40):
        depois.definir(16, y, (100, 0, 0))
    assert metricas_cena(depois).media > 0.0
    assert diferenca_cena(antes, depois) > 0.0


def test_brilho_de_pixel_usa_soma_e_luminancia() -> None:
    imagem = ImagemFalsa(2, 1)
    imagem.definir(0, 0, (10, 10, 10))
    imagem.definir(1, 0, (255, 255, 255))
    assert not pixel_aceso(imagem, 0, 0)
    assert pixel_aceso(imagem, 1, 0)
    assert not pixel_portal_claro(imagem, 0, 0)
    assert pixel_portal_claro(imagem, 1, 0)
    assert luminancia((255, 0, 0)) > 76.0


def test_ler_teclado_pin_reconhece_digitos_e_mapa() -> None:
    imagem = ImagemFalsa(260, 110)
    for indice, digito in enumerate("12345"):
        imagem.desenhar_digito(digito, 20 + indice * 35, 20)
    for indice, digito in enumerate("67890"):
        imagem.desenhar_digito(digito, 20 + indice * 35, 60)
    layout = ler_teclado_pin(
        imagem,
        x_origem=10,
        y_origem=10,
        limite_y=52,
        largura=220,
        altura=95,
    )
    assert layout.linha1 == "12345"
    assert layout.linha2 == "67890"
    assert layout.total == 10
    assert layout.completo
    assert layout.coordenada("1") == (21, 23)
    assert layout.coordenada("6") == (22, 63)
    assert layout.coordenada("0") == (162, 63)
    assert layout.coordenada("x") is None


def test_ler_teclado_pin_sem_glifos_ou_fora_da_imagem() -> None:
    vazia = ImagemFalsa(100, 100)
    layout = ler_teclado_pin(vazia, x_origem=10, y_origem=10, limite_y=50)
    assert layout.total == 0
    assert not layout.completo
    fora = ler_teclado_pin(vazia, x_origem=200, y_origem=200, limite_y=250)
    assert fora.total == 0


def test_contar_asteriscos_filtra_dimensoes_dos_componentes() -> None:
    imagem = ImagemFalsa(132, 26)
    imagem.bloco(4, 4, 4, 5, (255, 255, 255))
    imagem.bloco(20, 4, 3, 4, (255, 255, 255))
    imagem.bloco(40, 4, 2, 12, (255, 255, 255))
    imagem.bloco(60, 4, 10, 4, (255, 255, 255))
    imagem.bloco(80, 4, 1, 2, (255, 255, 255))
    assert contar_asteriscos(imagem) == 2
