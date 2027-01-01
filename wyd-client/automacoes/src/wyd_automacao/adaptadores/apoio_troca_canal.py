"""Apoio local para a selecao do canal 2 depois que o ECAP encerra a captura.

O cliente 7662 disca 8281 fixo e faz eco UDP nessa porta; depois de `troca_emitida`
o ECAP libera o loopback e este apoio mantem TCP/UDP em `127.0.0.2:8281` ate o
cliente concluir a troca.
"""

from __future__ import annotations

import contextlib
import ctypes
import socket
import threading
import time
from typing import Any, cast

from wyd_automacao.adaptadores.tunel_loopback import TunelLoopback
from wyd_automacao.dominio.canais_binario import HOST_CANAL2_TROCA


class _EcoUdp:
    def __init__(self, host: str, port: int) -> None:
        self._parar = threading.Event()
        self._socket = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self._socket.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self._socket.bind((host, port))
        self._socket.settimeout(0.2)
        self._thread = threading.Thread(target=self._ecoar, daemon=True)
        self._thread.start()

    def _ecoar(self) -> None:
        while not self._parar.is_set():
            try:
                dados, endereco = self._socket.recvfrom(2048)
            except TimeoutError:
                continue
            except OSError:
                break
            with contextlib.suppress(OSError):
                self._socket.sendto(dados, endereco)

    def fechar(self) -> None:
        self._parar.set()
        with contextlib.suppress(OSError):
            self._socket.close()
        self._thread.join(timeout=1.0)


class ApoioTrocaCanalLocal:
    """TCP/UDP do canal 2 em `127.0.0.3:8281`."""

    def __init__(self, peer_canal2: str) -> None:
        host, sep, porta = peer_canal2.rpartition(":")
        if not sep or not host or not porta.isdigit():
            raise ValueError(f"peer-canal2 invalido: {peer_canal2}")
        self._tunel = TunelLoopback(
            host,
            int(porta),
            escuta_host=HOST_CANAL2_TROCA,
            escuta_porta=8281,
        )
        self._udp: list[_EcoUdp] = []
        limite = time.monotonic() + 5.0
        while True:
            try:
                self._udp.append(_EcoUdp(HOST_CANAL2_TROCA, 8281))
                break
            except OSError:
                if time.monotonic() >= limite:
                    raise
                time.sleep(0.1)

    def fechar(self) -> None:
        for eco in self._udp:
            eco.fechar()
        self._tunel.fechar()

    @staticmethod
    def postar_evento(handle: int, mensagem: int, wparam: int, lparam: int) -> bool:
        """Envia mensagem da janela do cliente (teste do evento de rede)."""
        try:
            windll = cast(Any, ctypes).windll
            return bool(windll.user32.PostMessageW(handle, mensagem, wparam, lparam))
        except Exception:
            return False
