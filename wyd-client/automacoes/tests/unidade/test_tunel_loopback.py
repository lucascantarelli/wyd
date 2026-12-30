import socket
import threading
from collections.abc import Callable

from wyd_automacao.adaptadores.tunel_loopback import TunelLoopback, preparar_peer_loopback


def _esperar(condicao: Callable[[], bool]) -> bool:
    evento = threading.Event()
    for _ in range(50):
        if condicao():
            return True
        evento.wait(0.05)
    return condicao()


def _receber(sock: socket.socket, tamanho: int) -> bytes:
    dados = b""
    while len(dados) < tamanho:
        parte = sock.recv(tamanho - len(dados))
        if not parte:
            break
        dados += parte
    return dados


def test_preparar_peer_loopback_mantem_loopback() -> None:
    assert preparar_peer_loopback("127.0.0.1:8281") == ("127.0.0.1:8281", None)
    assert preparar_peer_loopback("localhost:8281") == ("localhost:8281", None)


def test_tunel_loopback_encaminha_dados_em_duas_direcoes() -> None:
    destino = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    destino.bind(("127.0.0.1", 0))
    destino.listen(1)
    porta_destino = int(destino.getsockname()[1])

    def servidor() -> None:
        conexao, _ = destino.accept()
        with conexao:
            assert conexao.recv(2) == b"oi"
            conexao.sendall(b"eco:oi")
        destino.close()

    thread_servidor = threading.Thread(target=servidor, daemon=True)
    thread_servidor.start()
    tunel = TunelLoopback("127.0.0.1", porta_destino)
    try:
        assert tunel.endereco.startswith("127.0.0.1:")
        porta = int(tunel.endereco.rsplit(":", 1)[1])
        with socket.create_connection(("127.0.0.1", porta), timeout=3) as cliente:
            cliente.sendall(b"oi")
            assert _receber(cliente, 6) == b"eco:oi"
    finally:
        tunel.fechar()
    thread_servidor.join(timeout=2)
    assert not thread_servidor.is_alive()


def test_tunel_loopback_fecha_escuta() -> None:
    tunel = TunelLoopback("127.0.0.1", 1)
    porta = int(tunel.endereco.rsplit(":", 1)[1])
    tunel.fechar()

    def porta_livre() -> bool:
        with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as sonda:
            return sonda.connect_ex(("127.0.0.1", porta)) != 0

    assert _esperar(porta_livre)
