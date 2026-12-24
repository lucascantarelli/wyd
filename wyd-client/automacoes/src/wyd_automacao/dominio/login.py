"""Tipos e regras puras do login e do runner de testes do cliente."""

from __future__ import annotations

import re
from dataclasses import dataclass, field

from wyd_automacao.dominio.resultado import StatusTeste

CONJUNTOS_LOGIN = ("todos", "ui", "recusas", "pin", "criacao")
NOME_TEC = "Encerramento e restauracao da sessao"
ESPERADO_TEC = "restore=0, arquivos e WYD.exe originais, processos limpos, motivo coerente"
ERRO_TROCA_PIN = "--troca-pin exige --conjunto pin ou todos"
_PIN = re.compile(r"^\d{4,6}$")


@dataclass(frozen=True, slots=True)
class Credenciais:
    """Credenciais sinteticas do fluxo; nunca sao impressas em relatorio."""

    usuario: str
    senha: str
    pin: str = ""


@dataclass(frozen=True, slots=True)
class LayoutPin:
    """Teclado 2x5 do PIN lido por OCR (5 digitos por linha)."""

    linha1: str = ""
    linha2: str = ""
    mapa: tuple[tuple[str, tuple[int, int]], ...] = field(default=(), compare=False, repr=False)

    @property
    def total(self) -> int:
        return len(self.linha1) + len(self.linha2)

    @property
    def completo(self) -> bool:
        return len(self.linha1) == 5 and len(self.linha2) == 5 and self.total == 10

    def coordenada(self, digito: str) -> tuple[int, int] | None:
        """Coordenada de tela do digito lido no teclado do PIN."""
        for chave, valor in self.mapa:
            if chave == digito:
                return valor
        return None


@dataclass(frozen=True, slots=True)
class ResultadoParada:
    """Resultado de encerrar a sessao, nos campos conferidos por `Stop-Ctx`."""

    completa: bool = False
    motivo: str = "stop"
    verify_exit: int = 0
    restore_exit: int = 0
    cliente_restaurado: bool = True
    serverlist_original: bool = True
    sn_original: bool = True
    ecap_ativo: bool = False
    wyd_ativo: bool = False

    @property
    def processos_limpos(self) -> bool:
        return not self.ecap_ativo and not self.wyd_ativo

    @property
    def arquivos_originais(self) -> bool:
        return self.serverlist_original and self.sn_original

    def ok(self, *, verificar_completa: bool = False) -> bool:
        """Confere os mesmos criterios de `Stop-Ctx` (motivo ja conferido)."""
        valido = (
            self.restore_exit == 0
            and self.cliente_restaurado
            and self.arquivos_originais
            and self.processos_limpos
        )
        if verificar_completa:
            valido = valido and self.completa and self.verify_exit == 0
        return valido

    def observacao(self) -> str:
        return (
            f"completa={self.completa} motivo={self.motivo} verify={self.verify_exit}"
            f" restore={self.restore_exit} cliente_restaurado={self.cliente_restaurado}"
            f" arquivos_originais={self.arquivos_originais}"
            f" processos_limpos={self.processos_limpos}"
        )


@dataclass(frozen=True, slots=True)
class ObservacaoCaso:
    """Observacao de um caso medido pelo executor (sintetico ou real)."""

    id: str
    observado: str
    status: StatusTeste
    evidencia: str = ""


@dataclass(frozen=True, slots=True)
class MetricasRetry:
    """Chamadas e eventos cronometrados de um cenario de retry."""

    marcas: tuple[tuple[str, int], ...]
    envios_ms: tuple[int, ...]
    cliques: tuple[tuple[int, int, int], ...]
    focos: int
    total_ms: int
    eventos: tuple[str, ...]


@dataclass(frozen=True, slots=True)
class ResultadoCenarioRetry:
    """Resultado comparavel ao relatorio de `simular-demora-proxying.ps1`."""

    nome: str
    atraso_ms: int
    total_ms: int
    ok: bool
    marcas: tuple[str, ...]
    marcas_ms: tuple[int, ...]
    envios: int
    envios_ms: tuple[int, ...]
    cliques: int
    cliques_ms: tuple[int, ...]
    clique_x: int
    clique_y: int
    focos: int
    tem_cred: bool
    tem_retry: bool
    tem_proxying: bool
    indice_cred: int
    indice_retry: int
    indice_proxy: int
    eventos: tuple[str, ...] = ()

    def linha_relatorio(self) -> str:
        status = "PASS" if self.ok else "FALHA"
        clique = f" clique={self.clique_x},{self.clique_y}" if self.nome == "atraso" else ""
        return (
            f"- {self.nome} ({self.atraso_ms} ms): {status}"
            f" marcas={','.join(self.marcas)}"
            f" marcas_ms={','.join(str(ms) for ms in self.marcas_ms)}"
            f" envios={self.envios}"
            f" envios_ms={','.join(str(ms) for ms in self.envios_ms)}"
            f" cliques={self.cliques}"
            f" cliques_ms={','.join(str(ms) for ms in self.cliques_ms)}"
            f"{clique}"
            f" proxying={self.tem_proxying}"
            f" ordem={self.indice_cred}/{self.indice_retry}/{self.indice_proxy}"
            f" total_ms={self.total_ms}"
        )

    def linha_console(self) -> str:
        status = "PASS" if self.ok else "FALHA"
        return (
            f"CENARIO {self.nome} ms={self.atraso_ms} status={status}"
            f" marcas={','.join(self.marcas)} envios={self.envios}"
            f" cliques={self.cliques} total_ms={self.total_ms}"
        )


def normalizar_conjunto(valor: str) -> str:
    """Normaliza e valida o conjunto (`todos`, `ui`, `recusas`, `pin`, `criacao`)."""
    conjunto = valor.strip().lower()
    if conjunto not in CONJUNTOS_LOGIN:
        raise ValueError("conjunto deve ser todos, ui, recusas, pin ou criacao")
    return conjunto


def quer_conjunto(conjunto: str, nome: str) -> bool:
    return conjunto == "todos" or conjunto == nome


def validar_troca_pin(conjunto: str, troca_pin: bool) -> None:
    """Equivale ao throw de `testes-login.ps1` para `-TrocaPin`."""
    if troca_pin and not quer_conjunto(conjunto, "pin"):
        raise ValueError(ERRO_TROCA_PIN)


def pin_deslocado(pin: str) -> str:
    """Deriva PIN de teste (cada digito +1 mod 10) como `Get-WydPinDeslocado`."""
    if not _PIN.fullmatch(pin):
        raise ValueError("PIN de teste fora da politica de 4 a 6 digitos")
    novo = "".join(str((int(digito) + 1) % 10) for digito in pin)
    if novo == pin:
        raise ValueError("novo PIN igual ao original")
    return novo
