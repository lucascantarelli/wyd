from pathlib import Path

import pytest
from apoio_f5 import ImagemFalsa, JanelaFalsa, TelaFalsa

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.aplicacao.leitura_ocr import (
    contar_asteriscos_senha,
    ler_layout_pin,
    ler_layout_pin_da_area,
    ler_regiao_ocr,
    salvar_cena_cliente,
)
from wyd_automacao.dominio.ocr import LeituraOcr, RegiaoOcr


def _imagem_pin() -> ImagemFalsa:
    imagem = ImagemFalsa(600, 450)
    for indice, digito in enumerate("12345"):
        imagem.desenhar_digito(digito, 280 + indice * 30, 290)
    for indice, digito in enumerate("67890"):
        imagem.desenhar_digito(digito, 280 + indice * 30, 335)
    return imagem


def test_ler_layout_pin_usa_area_do_cliente_e_salva_png(tmp_path: Path) -> None:
    janela = JanelaFalsa()
    tela = TelaFalsa(imagem=_imagem_pin(), gravar=True)
    destino = tmp_path / "pin.png"
    layout = ler_layout_pin(tela=tela, janela=janela, handle=10, capturar_png=destino)
    assert layout.linha1 == "12345"
    assert layout.linha2 == "67890"
    assert layout.completo
    assert layout.coordenada("4") is not None
    assert destino.read_bytes() == b"png"
    assert tela.salvos == [(destino, 1)]


def test_ler_layout_pin_da_area_le_a_mesma_imagem_sem_capturar_de_novo() -> None:
    layout = ler_layout_pin_da_area(_imagem_pin())
    assert layout.linha1 == "12345"
    assert layout.linha2 == "67890"
    assert layout.completo


def test_ler_layout_pin_rejeita_area_invalida() -> None:
    janela = JanelaFalsa()
    janela.retangulo = janela.retangulo.__class__(x=0, y=0, largura=0, altura=600)
    with pytest.raises(ValueError, match="area do cliente invalida"):
        ler_layout_pin(tela=TelaFalsa(), janela=janela, handle=10)


def test_contar_asteriscos_senha_captura_regiao_correta() -> None:
    janela = JanelaFalsa()

    def capturar(x: int, y: int, largura: int, altura: int) -> ImagemFalsa:
        _ = (x, y)
        imagem = ImagemFalsa(largura, altura)
        imagem.bloco(4, 4, 4, 5, (255, 255, 255))
        imagem.bloco(20, 4, 4, 5, (255, 255, 255))
        return imagem

    tela = TelaFalsa(ao_capturar=capturar)
    assert contar_asteriscos_senha(tela=tela, janela=janela, handle=10) == 2
    assert tela.regioes == [(3 + 379, 26 + 285, 132, 26)]


class OcrPorEscala:
    def __init__(self, tela: TelaFalsa, respostas: dict[int, tuple[str, ...] | Exception]) -> None:
        self._tela = tela
        self._respostas = respostas
        self.chamadas: list[Path] = []

    def ler_linhas(self, caminho_png: Path) -> tuple[str, ...]:
        self.chamadas.append(caminho_png)
        resposta = self._respostas[self._tela.escala_de(caminho_png)]
        if isinstance(resposta, Exception):
            raise resposta
        return resposta


def test_ler_regiao_ocr_escolhe_melhor_escala_e_mantem_melhor_tmp(tmp_path: Path) -> None:
    janela = JanelaFalsa()
    tela = TelaFalsa(gravar=True)
    ocr = OcrPorEscala(
        tela,
        {
            2: ("ID",),
            3: ("ID muito curto.",),
            4: RuntimeError("falhou"),
        },
    )
    temp_dir = tmp_path / "tmp"
    temp_dir.mkdir()
    regiao = RegiaoOcr(10, 20, 100, 30, (2, 3, 4))
    leitura = ler_regiao_ocr(
        tela=tela,
        ocr=ocr,
        janela=janela,
        arquivos=ArquivosSistema(),
        handle=10,
        regiao=regiao,
        temp_dir=temp_dir,
    )
    assert leitura.texto == "ID muito curto."
    assert leitura.linhas == ("ID muito curto.",)
    assert leitura.escala == 3
    assert Path(leitura.png).is_file()
    assert len(list(temp_dir.glob("wyd-ocr-*.png"))) == 1
    assert tela.regioes[0] == (3 + 10, 26 + 20, 100, 30)


def test_ler_regiao_ocr_grava_evidencia_e_limpa_temporarios(tmp_path: Path) -> None:
    janela = JanelaFalsa()
    tela = TelaFalsa(gravar=True)
    ocr = OcrPorEscala(
        tela,
        {
            3: ("Selecionar outro servidor?",),
            2: RuntimeError("sem texto"),
        },
    )
    temp_dir = tmp_path / "tmp"
    temp_dir.mkdir()
    evidencias = tmp_path / "ev"
    regiao = RegiaoOcr(1, 2, 30, 40, (2, 3))
    leitura = ler_regiao_ocr(
        tela=tela,
        ocr=ocr,
        janela=janela,
        arquivos=ArquivosSistema(),
        handle=10,
        regiao=regiao,
        temp_dir=temp_dir,
        evidencias_dir=evidencias,
        nome_evidencia="dialogo",
    )
    assert leitura.texto == "Selecionar outro servidor?"
    assert leitura.escala == 3
    assert leitura.png == str(evidencias / "ocr-dialogo.png")
    assert Path(leitura.png).is_file()
    assert list(temp_dir.glob("wyd-ocr-*.png")) == []
    assert tela.salvos[-1] == (evidencias / "ocr-dialogo.png", 3)


def test_ler_regiao_ocr_sem_leituras_devolve_vazio(tmp_path: Path) -> None:
    janela = JanelaFalsa()
    tela = TelaFalsa(gravar=True)
    ocr = OcrPorEscala(tela, {2: RuntimeError("falhou"), 3: RuntimeError("falhou")})
    temp_dir = tmp_path / "tmp"
    temp_dir.mkdir()
    leitura = ler_regiao_ocr(
        tela=tela,
        ocr=ocr,
        janela=janela,
        arquivos=ArquivosSistema(),
        handle=10,
        regiao=RegiaoOcr(0, 0, 10, 10, (2, 3)),
        temp_dir=temp_dir,
    )
    assert leitura == LeituraOcr()
    assert list(temp_dir.glob("wyd-ocr-*.png")) == []


def test_ler_regiao_ocr_aceita_nome_registrado_e_rejeita_desconhecido(tmp_path: Path) -> None:
    tela = TelaFalsa(gravar=True)
    ocr = OcrPorEscala(tela, {4: ("ID muito curto.",)})
    leitura = ler_regiao_ocr(
        tela=tela,
        ocr=ocr,
        janela=JanelaFalsa(),
        arquivos=ArquivosSistema(),
        handle=10,
        regiao="mensagem",
        temp_dir=tmp_path,
    )
    assert leitura.texto == "ID muito curto."
    with pytest.raises(KeyError):
        ler_regiao_ocr(
            tela=tela,
            ocr=ocr,
            janela=JanelaFalsa(),
            arquivos=ArquivosSistema(),
            handle=10,
            regiao="desconhecida",
            temp_dir=tmp_path,
        )


def test_salvar_cena_cliente_grava_e_calcula_metricas(tmp_path: Path) -> None:
    janela = JanelaFalsa()
    tela = TelaFalsa(
        ao_capturar=lambda x, y, largura, altura: ImagemFalsa(largura, altura, (50, 50, 50))
    )
    destino = tmp_path / "cena.png"
    metricas = salvar_cena_cliente(tela=tela, janela=janela, handle=10, caminho=destino)
    assert metricas.media == 150.0
    assert metricas.escuro == 0.0
    assert metricas.cores == 1
    assert tela.salvos == [(destino, 1)]
    assert tela.regioes == [(3, 26, 800, 600)]
