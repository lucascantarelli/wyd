"""Porta de credenciais de login da automacao (`.env` ou ambiente)."""

from __future__ import annotations

from typing import Protocol

from wyd_automacao.dominio.login import Credenciais


class CredenciaisAmbiente(Protocol):
    """Entrega as credenciais de login sem expor valores fora da memoria."""

    def obter(self) -> Credenciais: ...
