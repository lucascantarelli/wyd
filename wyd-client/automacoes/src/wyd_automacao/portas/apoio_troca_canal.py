"""Porta do apoio local para a selecao do canal 2 durante a troca de servidor."""

from __future__ import annotations

from typing import Protocol


class ApoioTrocaCanal(Protocol):
    """Apoio de TCP/UDP escutando o canal 2 enquanto o cliente conclui a troca."""

    def fechar(self) -> None: ...

    def postar_evento(self, handle: int, mensagem: int, wparam: int, lparam: int) -> bool: ...
