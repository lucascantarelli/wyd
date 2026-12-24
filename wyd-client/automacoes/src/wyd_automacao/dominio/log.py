"""Parsers puros de logs do servidor e eventos JSONL da captura."""

from __future__ import annotations

import re
from collections.abc import Iterable, Mapping
from dataclasses import dataclass
from types import MappingProxyType
from typing import Any

from pydantic import BaseModel, ConfigDict, Field

from wyd_automacao.dominio.validacao import sem_bom

_CAMPO = re.compile(r"(?:^|\s)([A-Za-z_][A-Za-z0-9_]*)=(\S+)")
_FALHAS_VISIBILIDADE = frozenset({"visibilidade_entrega_falhou", "visibilidade_construcao_falhou"})


@dataclass(frozen=True, slots=True)
class RegistroLog:
    """Linha de log `chave=valor` do servidor, com campos extraidos em ordem."""

    linha: str
    campos: Mapping[str, str]

    @classmethod
    def de_linha(cls, linha: str) -> RegistroLog:
        campos: dict[str, str] = {}
        for achado in _CAMPO.finditer(linha):
            campos.setdefault(achado.group(1), achado.group(2))
        return cls(linha=linha, campos=MappingProxyType(campos))

    def campo(self, nome: str, padrao: str = "") -> str:
        """Devolve o valor do campo ou o padrao quando ausente."""
        return self.campos.get(nome, padrao)

    @property
    def evento(self) -> str:
        return self.campo("event")

    @property
    def resultado(self) -> str:
        return self.campo("result")

    def inteiro(self, nome: str, padrao: int | None = None) -> int | None:
        """Converte um campo inteiro; ausente ou invalido devolve o padrao."""
        valor = self.campo(nome)
        if not valor:
            return padrao
        try:
            return int(valor)
        except ValueError:
            return padrao


@dataclass(frozen=True, slots=True)
class FatiaLog:
    """Resultado de `Get-LinhasDesdeLog`: total atual e linhas a partir do cursor."""

    total: int
    linhas: tuple[str, ...]


def linhas_desde(linhas: Iterable[str], desde: int = 0) -> FatiaLog:
    """Recorta o log a partir do cursor, limitando aos valores validos."""
    todas = tuple(linhas)
    inicio = max(0, min(desde, len(todas)))
    return FatiaLog(total=len(todas), linhas=todas[inicio:])


def ler_registros(linhas: Iterable[str]) -> tuple[RegistroLog, ...]:
    """Interpreta linhas nao vazias como registros `chave=valor`."""
    return tuple(RegistroLog.de_linha(linha) for linha in linhas if linha.strip())


def resumir_linhas(linhas: Iterable[str], *, max_linhas: int = 3, limite: int = 700) -> str:
    """Reproduz `Resumir-Linhas`: ultimas linhas nao vazias, truncadas em `limite`."""
    validas = [linha for linha in linhas if linha]
    selecionadas = validas[-max_linhas:] if max_linhas > 0 else []
    if not selecionadas:
        return "(sem linhas)"
    texto = " | ".join(selecionadas)
    if len(texto) > limite:
        return texto[:limite] + "..."
    return texto


def linhas_falha_visibilidade(linhas: Iterable[str]) -> tuple[str, ...]:
    """Linhas com `result=visibilidade_entrega_falhou` ou `..._construcao_falhou`."""
    return tuple(
        linha for linha in linhas if RegistroLog.de_linha(linha).resultado in _FALHAS_VISIBILIDADE
    )


def linhas_com_falhas_construcao(linhas: Iterable[str]) -> tuple[str, ...]:
    """Linhas cujo campo `falhas_construcao` e maior que zero."""
    ruins: list[str] = []
    for linha in linhas:
        valor = RegistroLog.de_linha(linha).inteiro("falhas_construcao")
        if valor is not None and valor > 0:
            ruins.append(linha)
    return tuple(ruins)


def tem_recusa(linhas: Iterable[str], motivo: str | None = None) -> bool:
    """Equivale a `result=recusado` (com motivo) ou `result=recusado .*reason=<motivo>`."""
    return any(
        registro.resultado == "recusado" and (motivo is None or registro.campo("reason") == motivo)
        for registro in ler_registros(linhas)
    )


def tem_pin_ok(
    linhas: Iterable[str],
    *,
    modos: tuple[str, ...] = ("conferido", "cadastrado"),
    change: int = 0,
) -> bool:
    """Equivale a `event=pin result=ok account=... mode=... change=...`."""
    for registro in ler_registros(linhas):
        if (
            registro.evento == "pin"
            and registro.resultado == "ok"
            and registro.campo("account")
            and registro.campo("mode") in modos
            and registro.inteiro("change") == change
        ):
            return True
    return False


def tem_pin_recusado(linhas: Iterable[str], *, motivo: str = "pin_incorreto") -> bool:
    """Equivale a `event=pin result=refused account=... reason=...`."""
    return any(
        registro.evento == "pin"
        and registro.resultado == "refused"
        and bool(registro.campo("account"))
        and registro.campo("reason") == motivo
        for registro in ler_registros(linhas)
    )


def slot_em_cena(linhas: Iterable[str]) -> int | None:
    """Ultimo `slot=<n>` de uma linha `result=em_cena`, como o laco do PS1."""
    slot: int | None = None
    for registro in ler_registros(linhas):
        if registro.resultado == "em_cena":
            valor = registro.inteiro("slot")
            if valor is not None:
                slot = valor
    return slot


def tem_em_cena(linhas: Iterable[str], *, slot: int | None = None) -> bool:
    """Confere `result=em_cena`, opcionalmente com o slot esperado."""
    for registro in ler_registros(linhas):
        if registro.resultado == "em_cena" and (slot is None or registro.inteiro("slot") == slot):
            return True
    return False


def tem_tolerado(linhas: Iterable[str], *, camada: str, size: int) -> bool:
    """Equivale a `tolerado camada=<camada> size=<size>`."""
    for linha in linhas:
        if "tolerado" not in linha:
            continue
        registro = RegistroLog.de_linha(linha)
        if registro.campo("camada") == camada and registro.inteiro("size") == size:
            return True
    return False


class EventoCaptura(BaseModel):
    """Linha de `events.jsonl` do ECAP, com campos extras preservados."""

    model_config = ConfigDict(extra="allow", frozen=True, populate_by_name=True)

    evento: str = Field(alias="event", min_length=1)
    estado: str | None = Field(default=None, alias="state")
    nome: str | None = Field(default=None, alias="name")
    completo: bool | None = Field(default=None, alias="complete")
    motivo: str | None = Field(default=None, alias="reason")

    @property
    def dados(self) -> dict[str, Any]:
        """Campos extras da linha JSON (ex.: capture, listen, control)."""
        return dict(self.model_extra or {})


def ler_eventos_jsonl(texto: str) -> tuple[EventoCaptura, ...]:
    """Le JSONL de eventos; linhas vazias ou invalidas sao ignoradas."""
    eventos: list[EventoCaptura] = []
    for linha in sem_bom(texto).splitlines():
        if not linha.strip():
            continue
        try:
            eventos.append(EventoCaptura.model_validate_json(linha))
        except ValueError:
            continue
    return tuple(eventos)


def tem_evento(eventos: Iterable[EventoCaptura], nome: str) -> bool:
    """Informa se o fluxo contem um evento com o nome dado."""
    return any(evento.evento == nome for evento in eventos)


def tem_status_proxying(eventos: Iterable[EventoCaptura]) -> bool:
    """Equivale a `Test-WydConexaoAberta` (`event=status state=proxying`)."""
    return any(evento.evento == "status" and evento.estado == "proxying" for evento in eventos)
