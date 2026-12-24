"""Adaptador de processos Windows: inicio sem shell e consulta por tasklist."""

from __future__ import annotations

from wyd_automacao.adaptadores.processo import ProcessosSistema


class ProcessosWindows(ProcessosSistema):
    """Processos do Windows usados pelo launcher e pela recuperacao."""
