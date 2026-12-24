"""Portas do fluxo de login e do executor de casos da suite."""

from __future__ import annotations

from typing import Protocol

from wyd_automacao.dominio.casos_login import CasoLogin
from wyd_automacao.dominio.login import (
    Credenciais,
    LayoutPin,
    MetricasRetry,
    ObservacaoCaso,
    ResultadoParada,
)


class InterfaceLogin(Protocol):
    """Operacoes de UI/OCR/sessao usadas pelos fluxos de login."""

    def focar(self) -> None: ...

    def clicar(self, x: int, y: int) -> None: ...

    def enviar_login(self, usuario: str, senha: str) -> None: ...

    def enviar_pin(self, pin: str, layout: LayoutPin) -> None: ...

    def ler_layout_pin(self) -> LayoutPin: ...

    def salvar_tela(self, nome: str) -> str: ...

    def caminho_evidencia(self, nome: str) -> str: ...

    def marcar(self, nome: str) -> None: ...

    def tem_proxying(self) -> bool: ...

    def linhas_servidor(self) -> tuple[str, ...]: ...

    def abrir_contexto_pin(self, nome: str, evidencia: str) -> LayoutPin: ...

    def encerrar_sessao(self, motivo: str) -> ResultadoParada: ...

    def credenciais(self) -> Credenciais: ...


class ExecutorCasos(Protocol):
    """Executa uma linha do catalogo e devolve a observacao medida."""

    def executar(self, caso: CasoLogin) -> ObservacaoCaso: ...


class CenarioRetry(Protocol):
    """Prepara o cenario sintetico de retry e devolve as metricas coletadas."""

    def preparar(self, *, atraso_ms: int, evidencia_dir: str) -> None: ...

    def metricas(self) -> MetricasRetry: ...
