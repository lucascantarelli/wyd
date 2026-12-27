"""Adaptador de rede local: TCP e HTTP sem proxy (pre-voo dos fluxos)."""

from __future__ import annotations

import json
import socket
import urllib.error
import urllib.request


class RedeSistema:
    """Implementa `Rede` com socket e urllib, sem shell."""

    def tcp_conecta(self, host: str, porta: int, timeout_ms: int = 700) -> bool:
        try:
            with socket.create_connection((host, porta), timeout=timeout_ms / 1000.0):
                return True
        except OSError:
            return False

    def http_pronto(self, url: str, timeout_s: float = 3.0) -> bool:
        abertura = urllib.request.build_opener(urllib.request.ProxyHandler({}))
        try:
            with abertura.open(url, timeout=timeout_s) as resposta:
                if int(resposta.status) != 200:
                    return False
                corpo = resposta.read().decode("utf-8", errors="replace")
        except OSError, ValueError, urllib.error.HTTPError:
            return False
        try:
            dados = json.loads(corpo)
        except ValueError:
            return False
        return isinstance(dados, dict) and dados.get("pronto") is True
