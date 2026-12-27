"""Adaptador de pidfile/parada do relay: arquivo e processo locais (Windows e POSIX)."""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path

from wyd_automacao.aplicacao.relay import consultar_pidfile, parar_relay
from wyd_automacao.dominio.recuperacao import PidfileRelay
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.processo import Processos
from wyd_automacao.portas.relogio import Relogio


@dataclass(frozen=True, slots=True)
class ControleRelaySistema:
    """Implementacao de `ControleRelay` para a CLI e a recuperacao, sem shell."""

    arquivos: Arquivos
    processos: Processos
    relogio: Relogio

    def consultar_pidfile(self, pidfile: Path) -> PidfileRelay:
        return consultar_pidfile(pidfile, arquivos=self.arquivos, processos=self.processos)

    def parar(self, pidfile: Path) -> bool:
        return parar_relay(
            pidfile,
            arquivos=self.arquivos,
            processos=self.processos,
            relogio=self.relogio,
        )
