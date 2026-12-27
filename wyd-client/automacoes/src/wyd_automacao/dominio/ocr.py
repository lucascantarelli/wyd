"""Normalizacao, similaridade e regioes de OCR do cliente 7662."""

from __future__ import annotations

import re
import unicodedata
from collections.abc import Iterable
from dataclasses import dataclass
from types import MappingProxyType

_MINIMO_PADRAO = 0.62
_NAO_ALNUM = re.compile(r"[^a-z0-9 ]")
_ESPACOS = re.compile(r"\s+")


@dataclass(frozen=True, slots=True)
class RegiaoOcr:
    """Retangulo relativo ao cliente e escalas tentadas pelo OCR."""

    x: int
    y: int
    largura: int
    altura: int
    escalas: tuple[int, ...]


@dataclass(frozen=True, slots=True)
class LeituraOcr:
    """Resultado de uma leitura de regiao (texto, linhas, PNG e escala)."""

    texto: str = ""
    linhas: tuple[str, ...] = ()
    png: str = ""
    escala: int = 0


REGIOES_OCR = MappingProxyType(
    {
        "mensagem": RegiaoOcr(250, 68, 420, 52, (4, 5, 3, 2)),
        "dialogo": RegiaoOcr(270, 140, 270, 210, (3, 2, 4)),
        "lista_servidores": RegiaoOcr(267, 224, 300, 280, (3, 2, 4)),
        "botoes_selecao": RegiaoOcr(256, 430, 340, 130, (3, 2, 4, 5)),
        "botoes_selecao_largo": RegiaoOcr(196, 360, 500, 240, (4,)),
        "login": RegiaoOcr(267, 181, 300, 230, (3, 2, 4)),
        "campo_id": RegiaoOcr(379, 262, 132, 26, (4, 3, 5)),
        "painel_personagem": RegiaoOcr(515, 40, 245, 400, (2, 3, 4)),
        "botao_conectar": RegiaoOcr(517, 374, 110, 32, (3, 4, 2)),
        "botao_voltar": RegiaoOcr(655, 374, 85, 32, (3, 4, 2)),
        "painel_classe": RegiaoOcr(515, 30, 255, 420, (3, 2, 4)),
        "tela": RegiaoOcr(0, 0, 800, 600, (2, 3)),
        "dialogo_exclusao": RegiaoOcr(270, 220, 270, 200, (3, 2, 4)),
    }
)


def normalizar_texto(texto: str | None) -> str:
    """Reproduz `ConvertTo-WydTextoNormalizado` (sem acento, minusculo, ASCII)."""
    if texto is None:
        return ""
    decomposto = unicodedata.normalize("NFD", texto)
    sem_marcas = "".join(
        caractere for caractere in decomposto if unicodedata.category(caractere) != "Mn"
    )
    minusculo = sem_marcas.lower()
    limpo = _NAO_ALNUM.sub(" ", minusculo)
    return _ESPACOS.sub(" ", limpo).strip()


def similaridade(a: str | None, b: str | None) -> float:
    """Similaridade normalizada 1 - distancia de Levenshtein / maior tamanho."""
    normalizado_a = normalizar_texto(a)
    normalizado_b = normalizar_texto(b)
    if not normalizado_a and not normalizado_b:
        return 1.0
    if not normalizado_a or not normalizado_b:
        return 0.0
    largura = len(normalizado_b)
    anterior = list(range(largura + 1))
    atual = [0] * (largura + 1)
    for i, char_a in enumerate(normalizado_a, start=1):
        atual[0] = i
        for j, char_b in enumerate(normalizado_b, start=1):
            custo = 0 if char_a == char_b else 1
            valor = min(
                anterior[j - 1] + custo,
                atual[j - 1] + 1,
                anterior[j] + 1,
            )
            atual[j] = valor
        anterior, atual = atual, anterior
    distancia = anterior[largura]
    return 1.0 - (distancia / max(len(normalizado_a), len(normalizado_b)))


def texto_esperado(
    texto: str | None,
    linhas: Iterable[str],
    esperado: str,
    *,
    minimo: float = _MINIMO_PADRAO,
) -> bool:
    """Reproduz `Test-WydTextoEsperado`."""
    alvo = normalizar_texto(esperado)
    if not texto:
        return False
    normalizado = normalizar_texto(texto)
    if normalizado == alvo or alvo in normalizado:
        return True
    if similaridade(normalizado, alvo) >= minimo:
        return True
    return any(similaridade(linha, esperado) >= minimo for linha in linhas)


def texto_contem(texto: str | None, termo: str) -> bool:
    """Reproduz `Test-WydTextoContem`."""
    if not texto:
        return False
    normalizado_termo = normalizar_texto(termo)
    if not normalizado_termo:
        return False
    return normalizado_termo in normalizar_texto(texto)
