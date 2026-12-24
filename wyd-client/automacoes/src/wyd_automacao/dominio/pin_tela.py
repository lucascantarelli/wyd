"""Leitura pura do teclado numerico do PIN e dos asteriscos da senha."""

from __future__ import annotations

from types import MappingProxyType

from wyd_automacao.dominio.login import LayoutPin
from wyd_automacao.dominio.tela import FontePixels, luminancia

GLIFOS_PIN = MappingProxyType(
    {
        "###./...#/...#/.##./...#/...#/###.": "3",
        ".##./#..#/#..#/.##./#..#/#..#/.##.": "8",
        ".##./#..#/#..#/.###/...#/...#/.##.": "9",
        "####/#.../#.../###./...#/...#/###.": "5",
        ".#./##./.#./.#./.#./.#./###": "1",
        ".##./#..#/#..#/#..#/#..#/#..#/.##.": "0",
        "...#./..##./.#.#./#..#./#####/...#./...#.": "4",
        "####/...#/..#./..#./.#../.#../#...": "7",
        ".##./#.../#.../###./#..#/#..#/.##.": "6",
        "###./...#/...#/..#./.#../#.../####": "2",
    }
)


def _coletar_pontos(
    imagem: FontePixels,
    *,
    x_origem: int,
    y_origem: int,
    largura: int,
    altura: int,
    limiar: float,
) -> set[tuple[int, int]]:
    max_x = min(x_origem + largura, imagem.largura) - 1
    max_y = min(y_origem + altura, imagem.altura) - 1
    if x_origem < 0 or y_origem < 0 or max_x < x_origem or max_y < y_origem:
        return set()
    pontos: set[tuple[int, int]] = set()
    for y in range(y_origem, max_y + 1):
        for x in range(x_origem, max_x + 1):
            if luminancia(imagem.pixel(x, y)) > limiar:
                pontos.add((x, y))
    return pontos


def _agrupar_componentes(
    pontos: set[tuple[int, int]],
) -> list[tuple[int, int, int, int, int, set[tuple[int, int]]]]:
    vistos: set[tuple[int, int]] = set()
    componentes: list[tuple[int, int, int, int, int, set[tuple[int, int]]]] = []
    for inicial in sorted(pontos):
        if inicial in vistos:
            continue
        pilha = [inicial]
        vistos.add(inicial)
        membros: set[tuple[int, int]] = set()
        while pilha:
            atual = pilha.pop()
            membros.add(atual)
            cx, cy = atual
            for ox in (-1, 0, 1):
                for oy in (-1, 0, 1):
                    if ox == 0 and oy == 0:
                        continue
                    vizinho = (cx + ox, cy + oy)
                    if vizinho in pontos and vizinho not in vistos:
                        vistos.add(vizinho)
                        pilha.append(vizinho)
        xs = [ponto[0] for ponto in membros]
        ys = [ponto[1] for ponto in membros]
        componentes.append((min(xs), max(xs), min(ys), max(ys), len(membros), membros))
    return componentes


def ler_teclado_pin(
    imagem: FontePixels,
    *,
    x_origem: int,
    y_origem: int,
    limite_y: int,
    largura: int = 275,
    altura: int = 95,
) -> LayoutPin:
    """Reconhece os 10 glifos brancos 3-5 x 7 px e devolve o layout com o mapa."""
    pontos = _coletar_pontos(
        imagem,
        x_origem=x_origem,
        y_origem=y_origem,
        largura=largura + 1,
        altura=altura + 1,
        limiar=190.0,
    )
    achados: list[tuple[int, int, int]] = []
    for minx, maxx, miny, maxy, quantidade, membros in _agrupar_componentes(pontos):
        largura_glifo = maxx - minx + 1
        altura_glifo = maxy - miny + 1
        if altura_glifo != 7 or largura_glifo < 2 or largura_glifo > 5 or quantidade < 8:
            continue
        linhas = [
            "".join("#" if (x, y) in membros else "." for x in range(minx, maxx + 1))
            for y in range(miny, maxy + 1)
        ]
        simbolo = GLIFOS_PIN.get("/".join(linhas))
        if simbolo is None:
            continue
        centro_x = round((minx + maxx) / 2)
        centro_y = round((miny + maxy) / 2)
        achados.append((centro_x, centro_y, int(simbolo)))
    achados.sort(key=lambda item: (item[1], item[0]))
    linha1 = "".join(
        str(digito) for x, y, digito in sorted(achados, key=lambda item: item[0]) if y < limite_y
    )
    linha2 = "".join(
        str(digito) for x, y, digito in sorted(achados, key=lambda item: item[0]) if y >= limite_y
    )
    mapa: dict[str, tuple[int, int]] = {}
    for x, y, digito in achados:
        mapa[str(digito)] = (x, y)
    return LayoutPin(
        linha1=linha1,
        linha2=linha2,
        mapa=tuple(mapa.items()),
    )


def contar_asteriscos(
    imagem: FontePixels,
    *,
    x_origem: int = 0,
    y_origem: int = 0,
    largura: int = 132,
    altura: int = 26,
) -> int:
    """Conta os componentes claros que correspondem a asteriscos no campo Senha."""
    pontos = _coletar_pontos(
        imagem,
        x_origem=x_origem,
        y_origem=y_origem,
        largura=largura,
        altura=altura,
        limiar=150.0,
    )
    contagem = 0
    for minx, maxx, miny, maxy, quantidade, _ in _agrupar_componentes(pontos):
        largura_glifo = maxx - minx + 1
        altura_glifo = maxy - miny + 1
        if 3 <= altura_glifo <= 10 and 2 <= largura_glifo <= 8 and quantidade >= 4:
            contagem += 1
    return contagem
