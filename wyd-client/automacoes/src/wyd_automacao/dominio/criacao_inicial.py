"""Fichas iniciais de TK, FM, BM e HT conferidas na automação real."""

from __future__ import annotations

from dataclasses import dataclass

from pydantic import BaseModel, ConfigDict, StrictInt, ValidationError

from wyd_automacao.dominio.coordenadas import (
    C_CLASSE_BEASTMASTER,
    C_CLASSE_FOEMA,
    C_CLASSE_HUNTRESS,
    C_CLASSE_TK,
)

OURO_INICIAL = 5_000_000
DEFESA_INICIAL = 4
DANO_INICIAL = 5
NIVEL_INICIAL = 1
XP_INICIAL = 0
_ITENS_BASE: tuple[tuple[int, int, int], ...] = (
    (16, 401, 120),
    (17, 406, 120),
    (18, 4130, 1),
    (19, 4144, 1),
    (79, 547, 1),
)


class _DadosIniciaisJson(BaseModel):
    """Validação estrita do JSON devolvido pela consulta do banco."""

    model_config = ConfigDict(extra="ignore")

    vivos: StrictInt
    classe: StrictInt
    nivel: StrictInt
    exp: StrictInt
    ouro: StrictInt
    hp: StrictInt
    mp: StrictInt
    hp_max: StrictInt
    mp_max: StrictInt
    ac_base: StrictInt
    ac_atual: StrictInt
    dano_base: StrictInt
    dano_atual: StrictInt
    atributos_base: tuple[StrictInt, StrictInt, StrictInt, StrictInt]
    atributos_atuais: tuple[StrictInt, StrictInt, StrictInt, StrictInt]
    itens: tuple[tuple[StrictInt, StrictInt, StrictInt], ...]


@dataclass(frozen=True, slots=True)
class DadosIniciaisBanco:
    """Linha da ficha inicial lida do banco descartável."""

    vivos: int
    classe: int
    nivel: int
    exp: int
    ouro: int
    hp: int
    mp: int
    hp_max: int
    mp_max: int
    ac_base: int
    ac_atual: int
    dano_base: int
    dano_atual: int
    atributos_base: tuple[int, int, int, int]
    atributos_atuais: tuple[int, int, int, int]
    itens: tuple[tuple[int, int, int], ...]

    @classmethod
    def de_json(cls, bruto: str | None) -> DadosIniciaisBanco | None:
        """Interpreta o JSON da consulta; devolve `None` para ausência ou lixo."""
        if not bruto:
            return None
        try:
            dados = _DadosIniciaisJson.model_validate_json(bruto)
        except ValidationError:
            return None
        return cls(
            vivos=dados.vivos,
            classe=dados.classe,
            nivel=dados.nivel,
            exp=dados.exp,
            ouro=dados.ouro,
            hp=dados.hp,
            mp=dados.mp,
            hp_max=dados.hp_max,
            mp_max=dados.mp_max,
            ac_base=dados.ac_base,
            ac_atual=dados.ac_atual,
            dano_base=dados.dano_base,
            dano_atual=dados.dano_atual,
            atributos_base=dados.atributos_base,
            atributos_atuais=dados.atributos_atuais,
            itens=dados.itens,
        )


@dataclass(frozen=True, slots=True)
class FichaInicial:
    """Valores esperados para criar uma classe no nível 1."""

    chave: str
    nome: str
    codigo: int
    marcador_ocr: str
    clique: tuple[int, int]
    hp_max: int
    mp_max: int
    atributos: tuple[int, int, int, int]
    face: int
    equipamento: tuple[int, int, int, int, int, int]

    @property
    def itens(self) -> tuple[tuple[int, int, int], ...]:
        """Inventário inicial completo, na ordem dos slots."""
        return (
            (0, self.face, 1),
            (1, self.equipamento[0], 1),
            (2, self.equipamento[1], 1),
            (3, self.equipamento[2], 1),
            (4, self.equipamento[3], 1),
            (5, self.equipamento[4], 1),
            (6, self.equipamento[5], 1),
            *_ITENS_BASE,
        )

    def divergencias(self, dados: DadosIniciaisBanco) -> tuple[str, ...]:
        """Lista os campos que diferem do esperado; vazia quando tudo confere."""
        erros: list[str] = []
        if dados.vivos != 1:
            erros.append(f"vivos={dados.vivos}")
        if dados.classe != self.codigo:
            erros.append(f"classe={dados.classe}")
        if dados.nivel != NIVEL_INICIAL:
            erros.append(f"nivel={dados.nivel}")
        if dados.exp != XP_INICIAL:
            erros.append(f"xp={dados.exp}")
        if dados.ouro != OURO_INICIAL:
            erros.append(f"ouro={dados.ouro}")
        if (dados.hp, dados.hp_max) != (self.hp_max, self.hp_max):
            erros.append(f"status_hp={dados.hp}/{dados.hp_max}")
        if (dados.mp, dados.mp_max) != (self.mp_max, self.mp_max):
            erros.append(f"status_mp={dados.mp}/{dados.mp_max}")
        if (dados.ac_base, dados.ac_atual) != (DEFESA_INICIAL, DEFESA_INICIAL):
            erros.append(f"defesa={dados.ac_base}/{dados.ac_atual}")
        if (dados.dano_base, dados.dano_atual) != (DANO_INICIAL, DANO_INICIAL):
            erros.append(f"dano={dados.dano_base}/{dados.dano_atual}")
        if dados.atributos_base != self.atributos:
            erros.append(f"attrs_base={dados.atributos_base}")
        if dados.atributos_atuais != self.atributos:
            erros.append(f"attrs={dados.atributos_atuais}")
        if dados.itens != self.itens:
            erros.append(f"itens={len(dados.itens)}")
        return tuple(erros)

    def resumo(self, dados: DadosIniciaisBanco) -> str:
        """Resumo curto para a observação do caso CRI-04."""
        atributos = "/".join(str(valor) for valor in dados.atributos_atuais)
        return (
            f"classe={dados.classe}"
            f" status={dados.hp}/{dados.hp_max},{dados.mp}/{dados.mp_max}"
            f" attrs={atributos} dano={dados.dano_atual} defesa={dados.ac_atual}"
            f" ouro={dados.ouro} xp={dados.exp} nivel={dados.nivel}"
            f" itens={len(dados.itens)}"
        )


FICHA_TRANSKNIGHT = FichaInicial(
    chave="TK",
    nome="TransKnight",
    codigo=0,
    marcador_ocr="ransKni",
    clique=C_CLASSE_TK,
    hp_max=83,
    mp_max=46,
    atributos=(8, 4, 7, 6),
    face=1,
    equipamento=(1103, 1115, 1127, 1139, 1151, 861),
)
FICHA_FOEMA = FichaInicial(
    chave="FM",
    nome="Foema",
    codigo=1,
    marcador_ocr="oema",
    clique=C_CLASSE_FOEMA,
    hp_max=61,
    mp_max=68,
    atributos=(5, 8, 5, 5),
    face=11,
    equipamento=(1251, 1265, 1277, 1289, 1301, 816),
)
FICHA_BEASTMASTER = FichaInicial(
    chave="BM",
    nome="BeastMaster",
    codigo=2,
    marcador_ocr="eastMaster",
    clique=C_CLASSE_BEASTMASTER,
    hp_max=71,
    mp_max=57,
    atributos=(6, 6, 9, 5),
    face=21,
    equipamento=(1403, 1406, 1409, 1412, 1415, 861),
)
FICHA_HUNTRESS = FichaInicial(
    chave="HT",
    nome="Huntress",
    codigo=3,
    marcador_ocr="untress",
    clique=C_CLASSE_HUNTRESS,
    hp_max=77,
    mp_max=61,
    atributos=(8, 9, 13, 6),
    face=31,
    equipamento=(1553, 1556, 1559, 1562, 1565, 816),
)

FICHAS_INICIAIS: tuple[FichaInicial, ...] = (
    FICHA_TRANSKNIGHT,
    FICHA_FOEMA,
    FICHA_BEASTMASTER,
    FICHA_HUNTRESS,
)
