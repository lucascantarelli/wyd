"""Roteiros da captura automatica no mundo (cenarios abertos do programa)."""

from __future__ import annotations

from collections.abc import Iterable
from dataclasses import dataclass

MARCA_ENTRADA = "cena-carregada"
_MARCA_RECUSA = "recusado"


@dataclass(frozen=True, slots=True)
class CenarioCaptura:
    """Cenario do programa com as acoes automaticas suportadas no cliente real."""

    nome: str
    acoes: tuple[str, ...]
    descricao: str
    capturar_painel: bool = False


CENARIOS: dict[str, CenarioCaptura] = {
    "F-selecao": CenarioCaptura(
        nome="F-selecao",
        acoes=(),
        descricao="login, painel de personagem com gold/pontos/atributos e entrada no mundo",
        capturar_painel=True,
    ),
    "F-esc": CenarioCaptura(
        nome="F-esc",
        acoes=("esc_personagem",),
        descricao="entra no mundo, abre ESC -> Personagem e verifica retorno a selecao",
        capturar_painel=True,
    ),
    "F-servidor": CenarioCaptura(
        nome="F-servidor",
        acoes=("esc_servidor",),
        descricao="entra no mundo, abre ESC -> Servidor e captura a tela",
    ),
    "F-cena": CenarioCaptura(
        nome="F-cena",
        acoes=("teleporte",),
        descricao="entra no mundo (Armia) e troca de mapa pelo portal (Armia -> Noatum)",
    ),
    "F-movimento": CenarioCaptura(
        nome="F-movimento",
        acoes=("mover",),
        descricao="entra no mundo e anda por cliques registrando result=passo",
    ),
    "F-habilidades": CenarioCaptura(
        nome="F-habilidades",
        acoes=("skillmaster",),
        descricao="abre o NPC Skillmaster e exercita ApplyBonus tipo 2 (sucesso e recusas)",
    ),
    "F-guilda": CenarioCaptura(
        nome="F-guilda",
        acoes=(),
        descricao="evidencia negativa: entra no mundo sem interface/handler de guilda",
    ),
    "F-login": CenarioCaptura(
        nome="F-login",
        acoes=(),
        descricao="recusa de credencial sintetica (use --credencial-invalida)",
    ),
    "F-combate": CenarioCaptura(
        nome="F-combate",
        acoes=(),
        descricao="captura base (login e cena); combate exige operador no cliente",
    ),
    "F-inventario": CenarioCaptura(
        nome="F-inventario",
        acoes=(),
        descricao="captura base (login e cena); inventario exige operador no cliente",
    ),
    "F-comercio": CenarioCaptura(
        nome="F-comercio",
        acoes=(),
        descricao="captura base (login e cena); compra/venda exige operador no cliente",
    ),
    "F-quest": CenarioCaptura(
        nome="F-quest",
        acoes=(),
        descricao="captura base (login e cena); quest exige operador no cliente",
    ),
    "F-chat": CenarioCaptura(
        nome="F-chat",
        acoes=(),
        descricao="captura base (login e cena); chat exige operador no cliente",
    ),
    "F-cidade": CenarioCaptura(
        nome="F-cidade",
        acoes=(),
        descricao="captura base (login e cena); NPC/loja/bau exigem operador no cliente",
    ),
    "F-treino": CenarioCaptura(
        nome="F-treino",
        acoes=(),
        descricao="captura base (login e cena); treino exige operador no cliente",
    ),
    "F-regeneracao": CenarioCaptura(
        nome="F-regeneracao",
        acoes=(),
        descricao="captura base (login e cena); HP/MP e pocoes exigem operador no cliente",
    ),
    "F-gm": CenarioCaptura(
        nome="F-gm",
        acoes=("gm_comandos",),
        descricao="exercita /gm heal, notice, set, item, save e goto no cliente real",
    ),
    "F-gm-recusa": CenarioCaptura(
        nome="F-gm-recusa",
        acoes=("gm_recusa",),
        descricao="envia /gm heal e confirma recusa por flag desligada ou conta sem papel",
    ),
    "F-gm-save": CenarioCaptura(
        nome="F-gm-save",
        acoes=("gm_save",),
        descricao="ajusta nivel, move para 2145,2147 e envia /gm save antes do relogin",
    ),
    "F-gm-relogin": CenarioCaptura(
        nome="F-gm-relogin",
        acoes=("gm_relogin",),
        descricao="confirma entrada no spawn apos relogin e restaura nivel e posicao",
    ),
    "F-arch": CenarioCaptura(
        nome="F-arch",
        acoes=(),
        descricao="captura base (login e cena); fluxo Mortal->Arch exige operador no cliente",
    ),
    "F-pvp": CenarioCaptura(
        nome="F-pvp",
        acoes=(),
        descricao="captura base (login e cena); PvP exige dois clientes e operador",
    ),
}

ACOES_CONHECIDAS: tuple[str, ...] = (
    "teleporte",
    "mover",
    "esc_personagem",
    "esc_servidor",
    "skillmaster",
    "gm_comandos",
    "gm_recusa",
    "gm_save",
    "gm_relogin",
)


def cenario_por_nome(nome: str) -> CenarioCaptura:
    """Devolve o roteiro do cenario; nome fora da lista e erro de uso."""
    cenario = CENARIOS.get(nome)
    if cenario is None:
        suportados = ", ".join(sorted(CENARIOS))
        raise ValueError(f"cenario sem roteiro automatico: {nome} (suportados: {suportados})")
    return cenario


def recusa_no_log(linhas: Iterable[str]) -> bool:
    """Informa se o log do servidor registrou recusa de login (`result=recusado`)."""
    return any(_MARCA_RECUSA in linha for linha in linhas)
