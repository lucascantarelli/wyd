"""Adaptador do relay dev-only de Restart: servidor asyncio e controle HTTP."""

from __future__ import annotations

import asyncio
import contextlib
import json
import os
import signal
import struct
import threading
import urllib.parse
import urllib.request
from collections.abc import Callable
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from typing import Any

from wyd_automacao.dominio.relay import (
    TAMANHO_MAX_QUADRO,
    TAMANHO_MIN_QUADRO,
    TIPO_RESTART,
    decodificar_quadro,
    descrever_direcao,
    descrever_inject,
    descrever_s2c_action,
    quadro_applybonus,
    quadros_kill,
    tabela_chaves_de_rust,
)

_RELATIVO_PALAVRAS = Path("crates/wyd-protocol/src/gerado/palavras.rs")


def _localizar_palavras_rs() -> Path:
    """Acha `palavras.rs` no wheel, no repositorio, no diretorio atual ou por override."""
    override = os.environ.get("WYD_PALAVRAS_RS")
    if override:
        return Path(override)
    candidatos = [Path(__file__).with_name("gerado") / "palavras.rs"]
    for base in (Path(__file__).resolve(), Path.cwd().resolve()):
        for pai in base.parents:
            candidatos.append(pai / _RELATIVO_PALAVRAS)
    for candidato in candidatos:
        if candidato.is_file():
            return candidato
    raise FileNotFoundError(
        "palavras.rs nao encontrado; rode no repositorio ou defina WYD_PALAVRAS_RS"
    )


def carregar_tabela_chaves(caminho: Path | None = None) -> tuple[int, ...]:
    """Le a KEY_TABLE do fonte Rust gerado do protocolo."""
    efetivo = caminho or _localizar_palavras_rs()
    return tabela_chaves_de_rust(efetivo.read_text(encoding="utf-8"))


def _emitir_padrao(mensagem: str) -> None:
    print(mensagem, flush=True)


class _ConexaoRelay:
    """Estado de uma conexao cliente <-> peer do relay."""

    def __init__(self, cliente: asyncio.StreamWriter, peer: asyncio.StreamWriter) -> None:
        self.cliente = cliente
        self.peer = peer
        self.trava_cliente = asyncio.Lock()
        self.trava_peer = asyncio.Lock()
        self.ultimo_kw = 35
        self.prefixo_ok = False


class ServidorRelay:
    """Relay TCP com controle HTTP local, mantendo o contrato do legado."""

    def __init__(
        self,
        *,
        peer_host: str,
        peer_port: int,
        tabela: tuple[int, ...],
        listen_host: str = "127.0.0.1",
        listen_port: int = 18290,
        ctl_port: int = 18291,
        ctl_host: str = "127.0.0.1",
        emitir: Callable[[str], None] | None = None,
        intervalo_kill: float = 0.5,
    ) -> None:
        self.peer_host = peer_host
        self.peer_port = peer_port
        self.tabela = tabela
        self.listen_host = listen_host
        self.listen_port = listen_port
        self.ctl_host = ctl_host
        self.ctl_port = ctl_port
        self.emitir = emitir or _emitir_padrao
        self.intervalo_kill = intervalo_kill
        self._atual: _ConexaoRelay | None = None
        self._loop: asyncio.AbstractEventLoop | None = None
        self._servidor_tcp: asyncio.AbstractServer | None = None
        self._clientes: set[asyncio.Task[None]] = set()
        self._http: HTTPServer | None = None
        self._http_thread: threading.Thread | None = None
        self._iniciado = False
        self.porta_escuta: int | None = None
        self.porta_ctl: int | None = None

    @staticmethod
    async def _fechar(writer: asyncio.StreamWriter) -> None:
        try:
            writer.close()
            await writer.wait_closed()
        except Exception:
            return

    async def _pump(
        self,
        conexao: _ConexaoRelay,
        origem: asyncio.StreamReader,
        destino: asyncio.StreamWriter,
        trava: asyncio.Lock,
        direcao: str,
    ) -> None:
        buf = bytearray()
        try:
            while True:
                dados = await origem.read(4096)
                if not dados:
                    return
                async with trava:
                    destino.write(dados)
                    await destino.drain()
                buf.extend(dados)
                if direcao == "C2S" and not conexao.prefixo_ok:
                    if len(buf) < 4:
                        continue
                    conexao.prefixo_ok = True
                    primeiro = struct.unpack_from("<H", buf, 0)[0]
                    if primeiro < TAMANHO_MIN_QUADRO or primeiro > TAMANHO_MAX_QUADRO:
                        self.emitir("C2S prefixo INITCODE 4B=" + bytes(buf[:4]).hex())
                        del buf[:4]
                        if len(buf) < 2:
                            continue
                while True:
                    if len(buf) < 2:
                        break
                    tamanho = struct.unpack_from("<H", buf, 0)[0]
                    if tamanho < TAMANHO_MIN_QUADRO or tamanho > TAMANHO_MAX_QUADRO:
                        self.emitir(
                            f"{direcao} enquadramento invalido size={tamanho} buf={len(buf)}"
                        )
                        buf.clear()
                        continue
                    if len(buf) < tamanho:
                        break
                    quadro = bytes(buf[:tamanho])
                    del buf[:tamanho]
                    info = decodificar_quadro(quadro, self.tabela)
                    if info is None:
                        self.emitir(f"{direcao} decode_invalido")
                        continue
                    if direcao == "C2S":
                        conexao.ultimo_kw = info.key_word
                    self.emitir(descrever_direcao(direcao, info))
                    if info.tipo == TIPO_RESTART:
                        self.emitir("C2S_RESTART_FRAME=" + quadro.hex())
                        self.emitir("C2S_RESTART_PLAIN=" + info.claro.hex())
                    if direcao == "S2C":
                        linha_acao = descrever_s2c_action(info)
                        if linha_acao is not None:
                            self.emitir(linha_acao)
        except Exception as exc:
            self.emitir(direcao + " erro_pump=" + repr(exc))

    async def _tratar_cliente(
        self,
        reader: asyncio.StreamReader,
        writer: asyncio.StreamWriter,
    ) -> None:
        tarefa = asyncio.current_task()
        if tarefa is not None:
            self._clientes.add(tarefa)
        try:
            await self.handle_client(reader, writer)
        finally:
            if tarefa is not None:
                self._clientes.discard(tarefa)

    async def handle_client(
        self,
        reader: asyncio.StreamReader,
        writer: asyncio.StreamWriter,
    ) -> None:
        try:
            peer_reader, peer_writer = await asyncio.open_connection(self.peer_host, self.peer_port)
        except Exception as exc:
            self.emitir("relay erro_peer connect=" + repr(exc))
            writer.close()
            return
        conexao = _ConexaoRelay(writer, peer_writer)
        self._atual = conexao
        self.emitir("relay conectado peer=" + self.peer_host + ":" + str(self.peer_port))
        tarefas = [
            asyncio.create_task(
                self._pump(conexao, reader, peer_writer, conexao.trava_cliente, "C2S")
            ),
            asyncio.create_task(
                self._pump(conexao, peer_reader, writer, conexao.trava_peer, "S2C")
            ),
        ]
        try:
            _, pendentes = await asyncio.wait(tarefas, return_when=asyncio.FIRST_COMPLETED)
            for tarefa in pendentes:
                tarefa.cancel()
            await asyncio.gather(*pendentes, return_exceptions=True)
        finally:
            for tarefa in tarefas:
                tarefa.cancel()
            await asyncio.gather(*tarefas, return_exceptions=True)
            if self._atual is conexao:
                self._atual = None
            await self._fechar(writer)
            await self._fechar(peer_writer)
            self.emitir("relay desconectado")

    async def _enviar_cliente(
        self,
        conexao: _ConexaoRelay,
        quadro: bytes,
        rotulo: str,
    ) -> None:
        info = decodificar_quadro(quadro, self.tabela)
        if info is None:
            raise ValueError("quadro injetado invalido")
        async with conexao.trava_cliente:
            conexao.cliente.write(quadro)
            await conexao.cliente.drain()
        self.emitir(descrever_inject(rotulo, quadro, info))

    async def applybonus(self, detail: int, target_id: int, client_id: int) -> bool:
        conexao = self._atual
        if conexao is None:
            self.emitir("INJECT falhou: sem conexao ativa")
            return False
        quadro = quadro_applybonus(
            detail=detail,
            target_id=target_id,
            client_id=client_id,
            key_word=conexao.ultimo_kw,
            tick=0,
            tabela=self.tabela,
        )
        info = decodificar_quadro(quadro, self.tabela)
        if info is None:
            raise ValueError("quadro ApplyBonus invalido")
        async with conexao.trava_cliente:
            conexao.peer.write(quadro)
            await conexao.peer.drain()
        self.emitir(descrever_inject("ApplyBonus-tipo2", quadro, info))
        return True

    async def kill(self, client_id: int, damage: int) -> bool:
        conexao = self._atual
        if conexao is None:
            self.emitir("INJECT falhou: sem conexao ativa")
            return False
        ataque, remove = quadros_kill(client_id, damage, conexao.ultimo_kw, self.tabela)
        await self._enviar_cliente(conexao, ataque, "AttackOne-letal")
        await asyncio.sleep(self.intervalo_kill)
        await self._enviar_cliente(conexao, remove, "RemoveMob-1")
        return True

    def _criar_handler_http(self) -> type[BaseHTTPRequestHandler]:
        servidor = self

        class ControleHttp(BaseHTTPRequestHandler):
            def do_GET(self) -> None:
                parsed = urllib.parse.urlparse(self.path)
                consulta = urllib.parse.parse_qs(parsed.query)
                try:
                    if parsed.path == "/status":
                        payload: dict[str, Any] = {"connection": servidor._atual is not None}
                    elif parsed.path == "/kill":
                        try:
                            cid = int(consulta.get("id", ["0"])[0])
                            dmg = int(consulta.get("damage", ["999999"])[0])
                            loop = servidor._loop
                            if loop is None:
                                ok = False
                            else:
                                futuro = asyncio.run_coroutine_threadsafe(
                                    servidor.kill(cid, dmg), loop
                                )
                                try:
                                    ok = bool(futuro.result(timeout=5))
                                except Exception:
                                    ok = False
                            payload = {"ok": ok, "client_id": cid, "damage": dmg}
                        except ValueError:
                            payload = {"ok": False, "erro": "parametros invalidos"}
                    elif parsed.path == "/applybonus":
                        try:
                            detail = int(consulta.get("detail", ["0"])[0])
                            target = int(consulta.get("target", ["0"])[0])
                            cid = int(consulta.get("client_id", ["0"])[0])
                            if detail <= 0 or target <= 0 or cid <= 0:
                                raise ValueError("parametros invalidos")
                            loop = servidor._loop
                            if loop is None:
                                ok = False
                            else:
                                futuro = asyncio.run_coroutine_threadsafe(
                                    servidor.applybonus(detail, target, cid), loop
                                )
                                try:
                                    ok = bool(futuro.result(timeout=5))
                                except Exception:
                                    ok = False
                            payload = {
                                "ok": ok,
                                "detail": detail,
                                "target": target,
                                "client_id": cid,
                            }
                        except ValueError:
                            payload = {"ok": False, "erro": "parametros invalidos"}
                    else:
                        payload = {"ok": False, "erro": "rota desconhecida"}
                except Exception as exc:
                    payload = {"ok": False, "erro": repr(exc)}
                dados = json.dumps(payload).encode()
                self.send_response(200)
                self.send_header("Content-Type", "application/json")
                self.send_header("Content-Length", str(len(dados)))
                self.end_headers()
                self.wfile.write(dados)
                servidor.emitir("CTL " + self.path + " -> " + str(payload))

            def log_message(self, format: str, *args: object) -> None:
                _ = (format, args)
                return

        return ControleHttp

    def _fechar_http(self) -> None:
        http = self._http
        thread = self._http_thread
        self._http = None
        self._http_thread = None
        if http is not None:
            with contextlib.suppress(Exception):
                http.shutdown()
            http.server_close()
        if thread is not None and thread is not threading.current_thread():
            thread.join(timeout=2)

    async def iniciar(self) -> None:
        if self._iniciado:
            raise RuntimeError("relay ja iniciado")
        self._loop = asyncio.get_running_loop()
        handler = self._criar_handler_http()
        try:
            http = HTTPServer((self.ctl_host, self.ctl_port), handler)
        except OSError as exc:
            raise RuntimeError(
                f"controle HTTP nao subiu em {self.ctl_host}:{self.ctl_port}: {exc}"
            ) from exc
        self._http = http
        self.porta_ctl = int(http.server_address[1])
        thread = threading.Thread(target=http.serve_forever, daemon=True)
        thread.start()
        self._http_thread = thread
        try:
            tcp = await asyncio.start_server(
                self._tratar_cliente, self.listen_host, self.listen_port
            )
        except OSError as exc:
            self._fechar_http()
            raise RuntimeError(
                f"relay nao subiu em {self.listen_host}:{self.listen_port}: {exc}"
            ) from exc
        self._servidor_tcp = tcp
        sockets = tcp.sockets or ()
        self.porta_escuta = int(sockets[0].getsockname()[1]) if sockets else self.listen_port
        self._iniciado = True
        self.emitir(
            "relay escutando "
            + self.listen_host
            + ":"
            + str(self.porta_escuta)
            + " peer="
            + self.peer_host
            + ":"
            + str(self.peer_port)
            + " ctl="
            + str(self.porta_ctl)
        )

    async def parar(self) -> None:
        if not self._iniciado:
            self._fechar_http()
            return
        self._iniciado = False
        tcp = self._servidor_tcp
        self._servidor_tcp = None
        if tcp is not None:
            tcp.close()
            await tcp.wait_closed()
        self._fechar_http()
        atual = self._atual
        if atual is not None:
            self._atual = None
            await self._fechar(atual.cliente)
            await self._fechar(atual.peer)
        tarefas = list(self._clientes)
        for tarefa in tarefas:
            tarefa.cancel()
        if tarefas:
            await asyncio.gather(*tarefas, return_exceptions=True)

    def _instalar_sinais(self, parar: asyncio.Event) -> None:
        loop = asyncio.get_running_loop()
        for sinal in (signal.SIGINT, signal.SIGTERM):
            try:
                loop.add_signal_handler(sinal, parar.set)
            except NotImplementedError, RuntimeError:

                def _tratar(
                    _sinal: int,
                    _quadro: object,
                    *,
                    evento: asyncio.Event = parar,
                    alvo: asyncio.AbstractEventLoop = loop,
                ) -> None:
                    alvo.call_soon_threadsafe(evento.set)

                signal.signal(sinal, _tratar)

    async def servir(self, parar: asyncio.Event | None = None) -> None:
        evento = parar if parar is not None else asyncio.Event()
        if parar is None:
            self._instalar_sinais(evento)
        await self.iniciar()
        try:
            await evento.wait()
        finally:
            await self.parar()


def consultar_status_relay(url: str, timeout: float = 2.0) -> dict[str, Any] | None:
    """Consulta GET /status do relay e devolve o JSON ou None se nao responder."""
    try:
        with urllib.request.urlopen(url, timeout=timeout) as resposta:  # noqa: S310
            if getattr(resposta, "status", 0) != 200:
                return None
            dados = json.loads(resposta.read().decode("utf-8"))
    except OSError, ValueError:
        return None
    if not isinstance(dados, dict) or "connection" not in dados:
        return None
    return dict(dados)
