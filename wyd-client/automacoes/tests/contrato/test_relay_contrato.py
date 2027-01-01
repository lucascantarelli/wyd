import asyncio
import json
import socket
import threading
import time
import urllib.request
from pathlib import Path
from typing import Any

from wyd_automacao.adaptadores.relay import (
    ServidorRelay,
    carregar_tabela_chaves,
    consultar_status_relay,
)

FIXTURES = Path(__file__).resolve().parents[1] / "fixtures"


class PeerFalso:
    def __init__(self) -> None:
        self.servidor = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        self.servidor.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self.servidor.bind(("127.0.0.1", 0))
        self.servidor.listen(1)
        self.porta = int(self.servidor.getsockname()[1])
        self.recebido = bytearray()
        self.conectado = threading.Event()
        self.parar = threading.Event()
        self.conexao: socket.socket | None = None
        self.thread = threading.Thread(target=self._rodar, daemon=True)
        self.thread.start()

    def _rodar(self) -> None:
        self.servidor.settimeout(5)
        try:
            conexao, _ = self.servidor.accept()
        except OSError:
            return
        self.conexao = conexao
        self.conectado.set()
        conexao.settimeout(0.1)
        while not self.parar.is_set():
            try:
                dados = conexao.recv(4096)
            except TimeoutError:
                continue
            except OSError:
                break
            if not dados:
                break
            self.recebido.extend(dados)

    def enviar(self, dados: bytes) -> None:
        assert self.conexao is not None
        self.conexao.sendall(dados)

    def fechar(self) -> None:
        self.parar.set()
        if self.conexao is not None:
            self.conexao.close()
        self.servidor.close()
        self.thread.join(timeout=2)


class RelayEmThread:
    def __init__(self, servidor: ServidorRelay) -> None:
        self.servidor = servidor
        self.loop: asyncio.AbstractEventLoop | None = None
        self._parar: asyncio.Event | None = None
        self._pronto = threading.Event()
        self._erro: BaseException | None = None
        self.thread = threading.Thread(target=self._rodar, daemon=True)
        self.thread.start()
        assert self._pronto.wait(5), f"relay nao iniciou: {self._erro!r}"

    def _rodar(self) -> None:
        loop = asyncio.new_event_loop()
        asyncio.set_event_loop(loop)
        self.loop = loop
        parar = asyncio.Event()
        self._parar = parar
        try:
            loop.run_until_complete(self.servidor.iniciar())
        except BaseException as exc:
            self._erro = exc
            self._pronto.set()
            loop.close()
            return
        self._pronto.set()
        try:
            loop.run_until_complete(parar.wait())
            loop.run_until_complete(self.servidor.parar())
        finally:
            loop.close()

    def parar(self) -> None:
        if self.loop is not None and self._parar is not None:
            self.loop.call_soon_threadsafe(self._parar.set)
        self.thread.join(timeout=5)


def _esperar(condicao: Any, timeout: float = 3.0) -> bool:
    limite = time.monotonic() + timeout
    while time.monotonic() < limite:
        if condicao():
            return True
        time.sleep(0.02)
    return bool(condicao())


def _get_json(url: str) -> dict[str, Any]:
    with urllib.request.urlopen(url, timeout=3) as resposta:  # noqa: S310
        return dict(json.loads(resposta.read().decode("utf-8")))


def _ler_exato(conexao: socket.socket, quantidade: int) -> bytes:
    dados = bytearray()
    while len(dados) < quantidade:
        bloco = conexao.recv(quantidade - len(dados))
        if not bloco:
            raise AssertionError("conexao fechou antes dos bytes esperados")
        dados.extend(bloco)
    return bytes(dados)


def test_servidor_relay_encaminha_injeta_e_responde_controle() -> None:
    vetores = json.loads((FIXTURES / "relay-paridade-20261224.json").read_text(encoding="utf-8"))
    tabela = carregar_tabela_chaves()
    peer = PeerFalso()
    logs: list[str] = []
    servidor = ServidorRelay(
        peer_host="127.0.0.1",
        peer_port=peer.porta,
        tabela=tabela,
        listen_port=0,
        ctl_port=0,
        emitir=logs.append,
        intervalo_kill=0.0,
    )
    relay = RelayEmThread(servidor)
    try:
        assert servidor.porta_escuta is not None
        assert servidor.porta_ctl is not None
        base = f"http://127.0.0.1:{servidor.porta_ctl}"
        assert _get_json(f"{base}/status") == {"connection": False}
        assert _get_json(f"{base}/kill?id=5&damage=10") == {
            "ok": False,
            "client_id": 5,
            "damage": 10,
        }
        assert _esperar(lambda: "INJECT falhou: sem conexao ativa" in logs)
        assert _get_json(f"{base}/kill?id=abc") == {
            "ok": False,
            "erro": "parametros invalidos",
        }
        assert _get_json(f"{base}/applybonus?detail=0&target=1&client_id=1") == {
            "ok": False,
            "erro": "parametros invalidos",
        }
        assert _get_json(f"{base}/desconhecido") == {
            "ok": False,
            "erro": "rota desconhecida",
        }
        assert _esperar(lambda: any("relay escutando" in linha for linha in logs))
        status_url = f"{base}/status"
        assert consultar_status_relay(status_url) == {"connection": False}

        with socket.create_connection(("127.0.0.1", servidor.porta_escuta), timeout=3) as cliente:
            cliente.settimeout(3)
            assert peer.conectado.wait(3)
            assert _esperar(lambda: _get_json(f"{base}/status") == {"connection": True})

            restart_wire = bytes.fromhex(vetores["restart"]["wire_hex"])
            cliente.sendall(restart_wire)
            assert _esperar(lambda: len(peer.recebido) >= len(restart_wire))
            assert bytes(peer.recebido[: len(restart_wire)]) == restart_wire
            assert _esperar(lambda: vetores["log"]["direcao_restart"] in logs)
            assert _esperar(lambda: "C2S_RESTART_FRAME=" + vetores["restart"]["wire_hex"] in logs)
            assert _esperar(lambda: "C2S_RESTART_PLAIN=" + vetores["restart"]["plain_hex"] in logs)

            action_wire = bytes.fromhex(vetores["action"]["wire_hex"])
            peer.enviar(action_wire)
            assert _ler_exato(cliente, len(action_wire)) == action_wire
            assert _esperar(lambda: vetores["log"]["direcao_action"] in logs)
            assert _esperar(lambda: vetores["log"]["s2c_action"] in logs)

            bonus = _get_json(f"{base}/applybonus?detail=5000&target=1036&client_id=115")
            assert bonus == {"ok": True, "detail": 5000, "target": 1036, "client_id": 115}
            assert _esperar(lambda: "INJECT ApplyBonus-tipo2" in "\n".join(logs))
            assert _esperar(lambda: any("CTL /applybonus?" in linha for linha in logs))

            resposta = _get_json(f"{base}/kill?id=123&damage=999999")
            assert resposta == {"ok": True, "client_id": 123, "damage": 999999}
            ataque = bytes.fromhex(vetores["kill"]["attack_wire_hex"])
            remove = bytes.fromhex(vetores["kill"]["remove_wire_hex"])
            injetados = _ler_exato(cliente, len(ataque) + len(remove))
            assert injetados == ataque + remove
            assert _esperar(lambda: vetores["log"]["inject_attack"] in logs)
            assert _esperar(lambda: vetores["log"]["inject_remove"] in logs)
            assert _esperar(lambda: any(linha.startswith("CTL /kill?") for linha in logs))

        assert _esperar(lambda: "relay desconectado" in logs)
        assert _esperar(lambda: _get_json(f"{base}/status") == {"connection": False})
    finally:
        relay.parar()
        peer.fechar()


def test_servidor_relay_registra_peer_indisponivel() -> None:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as tmp:
        tmp.bind(("127.0.0.1", 0))
        porta_fechada = int(tmp.getsockname()[1])
    logs: list[str] = []
    servidor = ServidorRelay(
        peer_host="127.0.0.1",
        peer_port=porta_fechada,
        tabela=carregar_tabela_chaves(),
        listen_port=0,
        ctl_port=0,
        emitir=logs.append,
        intervalo_kill=0.0,
    )
    relay = RelayEmThread(servidor)
    try:
        assert servidor.porta_escuta is not None
        assert servidor.porta_ctl is not None
        with socket.create_connection(("127.0.0.1", servidor.porta_escuta), timeout=3):
            assert _esperar(lambda: any("relay erro_peer connect=" in linha for linha in logs))
        base = f"http://127.0.0.1:{servidor.porta_ctl}"
        assert _get_json(f"{base}/status") == {"connection": False}
        assert consultar_status_relay(f"http://127.0.0.1:{servidor.porta_ctl}/nao-existe") is None
    finally:
        relay.parar()


def test_consultar_status_retorna_none_quando_nao_responde() -> None:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as tmp:
        tmp.bind(("127.0.0.1", 0))
        porta = int(tmp.getsockname()[1])
    assert consultar_status_relay(f"http://127.0.0.1:{porta}/status", timeout=0.5) is None
