"""Tunel TCP loopback efemero para o ECAP alcancar o peer remoto (ex.: WSL)."""

from __future__ import annotations

import contextlib
import ipaddress
import socket
import threading


def _host_loopback(host: str) -> bool:
    limpo = host.strip("[]")
    if limpo.lower() == "localhost":
        return True
    try:
        return ipaddress.ip_address(limpo).is_loopback
    except ValueError:
        return False


class TunelLoopback:
    """Escuta em `127.0.0.1:<porta efemera>` e encaminha conexoes ao peer remoto."""

    def __init__(
        self,
        host: str,
        port: int,
        *,
        escuta_host: str = "127.0.0.1",
        escuta_porta: int = 0,
    ) -> None:
        self._destino = (host.strip("[]"), port)
        self._parar = threading.Event()
        self._servidor = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        self._servidor.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self._servidor.bind((escuta_host, escuta_porta))
        self._servidor.listen(8)
        self._servidor.settimeout(0.2)
        self._endereco = self._servidor.getsockname()
        self._thread = threading.Thread(target=self._aceitar, daemon=True)
        self._thread.start()

    @property
    def endereco(self) -> str:
        """Endereco loopback que o ECAP recebe como `--peer`."""
        return f"{self._endereco[0]}:{self._endereco[1]}"

    def _aceitar(self) -> None:
        while not self._parar.is_set():
            try:
                cliente, endereco = self._servidor.accept()
            except TimeoutError:
                continue
            except OSError:
                break
            print(
                f"[tunel] accept escuta={self._endereco} origem={endereco} destino={self._destino}",
                flush=True,
            )
            threading.Thread(target=self._encaminhar, args=(cliente,), daemon=True).start()

    def _encaminhar(self, cliente: socket.socket) -> None:
        try:
            peer = socket.create_connection(self._destino, timeout=10.0)
        except OSError as erro:
            print(f"[tunel] falha destino={self._destino} erro={erro}", flush=True)
            cliente.close()
            return
        print(f"[tunel] conectado destino={self._destino}", flush=True)
        peer.settimeout(None)
        cliente.settimeout(None)
        with cliente, peer:
            ida = threading.Thread(target=self._copiar, args=(cliente, peer), daemon=True)
            ida.start()
            self._copiar(peer, cliente)
            ida.join(timeout=1.0)

    @staticmethod
    def _copiar(origem: socket.socket, destino: socket.socket) -> None:
        try:
            while True:
                dados = origem.recv(65536)
                if not dados:
                    break
                destino.sendall(dados)
        except OSError:
            pass
        finally:
            with contextlib.suppress(OSError):
                destino.shutdown(socket.SHUT_WR)

    def fechar(self) -> None:
        """Interrompe a escuta e libera a porta loopback."""
        self._parar.set()
        with contextlib.suppress(OSError):
            self._servidor.close()
        self._thread.join(timeout=1.0)


def preparar_peer_loopback(peer: str) -> tuple[str, TunelLoopback | None]:
    """Devolve o peer para o ECAP; host remoto vira um tunel loopback local."""
    host, sep, porta = peer.rpartition(":")
    if not sep or not host or not porta.isdigit():
        raise ValueError(f"peer invalido: {peer}")
    if _host_loopback(host):
        return peer, None
    tunel = TunelLoopback(host, int(porta))
    return tunel.endereco, tunel
