"""Leitura de tela: OCR multi-escala, teclado do PIN, asteriscos e cena."""

from __future__ import annotations

import uuid
from pathlib import Path

from wyd_automacao.dominio.coordenadas import (
    C_AREA_SENHA_ALTURA,
    C_AREA_SENHA_LARGURA,
    C_AREA_SENHA_X,
    C_AREA_SENHA_Y,
    C_PIN_LIMITE_Y,
    C_PIN_TECLADO_ALTURA,
    C_PIN_TECLADO_LARGURA,
    C_PIN_TECLADO_X,
    C_PIN_TECLADO_Y,
)
from wyd_automacao.dominio.login import LayoutPin
from wyd_automacao.dominio.ocr import (
    REGIOES_OCR,
    LeituraOcr,
    RegiaoOcr,
    normalizar_texto,
)
from wyd_automacao.dominio.pin_tela import contar_asteriscos, ler_teclado_pin
from wyd_automacao.dominio.tela import FontePixels, MetricasCena, metricas_cena
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.janela import Janela, Retangulo
from wyd_automacao.portas.ocr import Ocr
from wyd_automacao.portas.tela import Tela


def _area_valida(janela: Janela, handle: int) -> Retangulo:
    area = janela.area_cliente(handle)
    if area.largura <= 0 or area.altura <= 0:
        raise ValueError("area do cliente invalida")
    return area


def ler_layout_pin(
    *,
    tela: Tela,
    janela: Janela,
    handle: int,
    capturar_png: Path | None = None,
) -> LayoutPin:
    """Le o teclado 2x5 do PIN na area atual do cliente."""
    area = _area_valida(janela, handle)
    imagem = tela.capturar_tela()
    if capturar_png is not None:
        tela.salvar(imagem, capturar_png)
    return ler_teclado_pin(
        imagem,
        x_origem=area.x + C_PIN_TECLADO_X,
        y_origem=area.y + C_PIN_TECLADO_Y,
        largura=C_PIN_TECLADO_LARGURA,
        altura=C_PIN_TECLADO_ALTURA,
        limite_y=area.y + C_PIN_LIMITE_Y,
    )


def ler_layout_pin_da_area(imagem: FontePixels) -> LayoutPin:
    """Le o teclado 2x5 do PIN numa captura da area do cliente (800x600)."""
    return ler_teclado_pin(
        imagem,
        x_origem=C_PIN_TECLADO_X,
        y_origem=C_PIN_TECLADO_Y,
        largura=C_PIN_TECLADO_LARGURA,
        altura=C_PIN_TECLADO_ALTURA,
        limite_y=C_PIN_LIMITE_Y,
    )


def contar_asteriscos_senha(
    *,
    tela: Tela,
    janela: Janela,
    handle: int,
) -> int:
    """Conta os asteriscos visiveis no campo Senha da tela de Login."""
    area = _area_valida(janela, handle)
    imagem = tela.capturar_regiao(
        area.x + C_AREA_SENHA_X,
        area.y + C_AREA_SENHA_Y,
        C_AREA_SENHA_LARGURA,
        C_AREA_SENHA_ALTURA,
    )
    return contar_asteriscos(
        imagem,
        largura=C_AREA_SENHA_LARGURA,
        altura=C_AREA_SENHA_ALTURA,
    )


def ler_regiao_ocr(
    *,
    tela: Tela,
    ocr: Ocr,
    janela: Janela,
    arquivos: Arquivos,
    handle: int,
    regiao: str | RegiaoOcr,
    temp_dir: Path,
    evidencias_dir: Path | None = None,
    nome_evidencia: str = "ocr",
) -> LeituraOcr:
    """Captura a regiao em varias escalas e escolhe o melhor OCR normalizado."""
    alvo = REGIOES_OCR[regiao] if isinstance(regiao, str) else regiao
    area = _area_valida(janela, handle)
    melhor = LeituraOcr()
    melhor_peso = -1
    melhor_tmp: Path | None = None
    for escala in alvo.escalas:
        tmp = temp_dir / f"wyd-ocr-{uuid.uuid4().hex}.png"
        manter = False
        candidato: LeituraOcr | None = None
        try:
            imagem = tela.capturar_regiao(
                area.x + alvo.x,
                area.y + alvo.y,
                alvo.largura,
                alvo.altura,
            )
            tela.salvar(imagem, tmp, escala=escala)
            linhas = tuple(ocr.ler_linhas(tmp))
            texto = " ".join(linhas).strip()
            candidato = LeituraOcr(
                texto=texto,
                linhas=linhas,
                png="" if evidencias_dir is not None else str(tmp),
                escala=escala,
            )
        except Exception:
            candidato = None
        finally:
            if candidato is not None:
                peso = len(normalizar_texto(candidato.texto))
                if peso > melhor_peso:
                    melhor_peso = peso
                    if evidencias_dir is None:
                        if melhor_tmp is not None:
                            arquivos.remover(melhor_tmp)
                        melhor_tmp = tmp
                        manter = True
                    melhor = candidato
            if not manter:
                arquivos.remover(tmp)
    if evidencias_dir is not None:
        caminho = evidencias_dir / f"ocr-{nome_evidencia}.png"
        imagem = tela.capturar_regiao(
            area.x + alvo.x,
            area.y + alvo.y,
            alvo.largura,
            alvo.altura,
        )
        tela.salvar(imagem, caminho, escala=max(melhor.escala, 3))
        melhor = LeituraOcr(
            texto=melhor.texto,
            linhas=melhor.linhas,
            png=str(caminho),
            escala=melhor.escala,
        )
        if melhor_tmp is not None:
            arquivos.remover(melhor_tmp)
    elif melhor_tmp is not None:
        melhor = LeituraOcr(
            texto=melhor.texto,
            linhas=melhor.linhas,
            png=str(melhor_tmp),
            escala=melhor.escala,
        )
    return melhor


def salvar_cena_cliente(
    *,
    tela: Tela,
    janela: Janela,
    handle: int,
    caminho: Path,
) -> MetricasCena:
    """Salva a area do cliente em PNG e devolve suas metricas visuais."""
    area = _area_valida(janela, handle)
    imagem = tela.capturar_regiao(area.x, area.y, area.largura, area.altura)
    tela.salvar(imagem, caminho)
    return metricas_cena(imagem)
