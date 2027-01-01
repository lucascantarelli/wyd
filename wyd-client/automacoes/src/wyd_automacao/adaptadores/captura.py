"""Adaptador da CLI externa `wyd-captura` via `subprocess` sem shell."""

from __future__ import annotations

import json
import os
import subprocess
import time
import urllib.error
import urllib.request
from collections.abc import Mapping
from pathlib import Path
from typing import Any, Protocol, TextIO

from wyd_automacao.adaptadores.tunel_loopback import TunelLoopback, preparar_peer_loopback
from wyd_automacao.dominio.sessao import SessaoCaptura

HEALTH_URL_PADRAO = "http://127.0.0.1:17101/health"
LISTEN_PADRAO = "127.0.0.1:8281"
PEER_PADRAO = "127.0.0.1:18281"
ESPERA_READY_S = 90.0
INTERVALO_READY_S = 0.2


class _ProcessoIniciado(Protocol):
    returncode: int | None
    pid: int

    def poll(self) -> int | None: ...

    def wait(self, timeout: float | None = None) -> int: ...

    def terminate(self) -> None: ...

    def kill(self) -> None: ...


def _sem_proxy(url: str, *, timeout: float) -> tuple[int, str]:
    abertura = urllib.request.build_opener(urllib.request.ProxyHandler({}))
    try:
        with abertura.open(url, timeout=timeout) as resposta:
            return int(resposta.status), resposta.read().decode("utf-8", errors="replace")
    except urllib.error.HTTPError as exc:
        return int(exc.code), ""
    except OSError, ValueError:
        return 0, ""


class CapturaCliSistema:
    """Executa `wyd-captura start|mark|stop|verify|restore` com prazo."""

    def __init__(self, *, health_url: str | None = None) -> None:
        self._health_url = (
            health_url or os.environ.get("WYD_CAPTURE_HEALTH_URL") or HEALTH_URL_PADRAO
        )
        self._ativos: dict[str, tuple[_ProcessoIniciado, TextIO, TextIO]] = {}
        self._tunels: dict[str, TunelLoopback] = {}

    def _health_ok(self) -> bool:
        codigo, corpo = _sem_proxy(self._health_url, timeout=3.0)
        if codigo != 200:
            return False
        try:
            dados = json.loads(corpo)
        except ValueError:
            return False
        return isinstance(dados, dict) and (dados.get("ok") is True or dados.get("pronto") is True)

    def _executar(
        self,
        comando: list[str],
        timeout_segundos: float,
    ) -> tuple[int, str, str]:
        try:
            resultado = subprocess.run(  # noqa: S603
                comando,
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                timeout=timeout_segundos,
                check=False,
            )
        except subprocess.TimeoutExpired:
            return 124, "", "timeout"
        except OSError as exc:
            return 127, "", str(exc)
        return resultado.returncode, resultado.stdout, resultado.stderr

    def _iniciar_processo(
        self,
        comando: list[str],
        saida: TextIO,
        erro: TextIO,
        diretorio: Path,
        env: Mapping[str, str],
    ) -> _ProcessoIniciado:
        creationflags = getattr(subprocess, "CREATE_NO_WINDOW", 0) if os.name == "nt" else 0
        return subprocess.Popen(  # noqa: S603
            comando,
            cwd=str(diretorio),
            env=env,
            stdin=subprocess.DEVNULL,
            stdout=saida,
            stderr=erro,
            close_fds=True,
            creationflags=creationflags,
        )

    def iniciar(
        self,
        *,
        session_id: str,
        scenario: str,
        client_dir: Path,
        capture_root: Path,
        bin_dir: Path,
        logs_dir: Path,
        operator: str = "Automacao Dev",
        listen: str | None = None,
        peer: str | None = None,
        dois_canais: bool = False,
        canal2_host: str = "",
        sem_cliente_secs: int = 600,
        max_sessao_secs: int = 1800,
        ocioso_secs: int = 300,
        espera_ready_s: float | None = None,
    ) -> SessaoCaptura:
        """Sobe `wyd-captura start`, espera `ready` e devolve a sessao.

        `listen` e `peer` aceitam override por `WYD_CAPTURE_LISTEN` e
        `WYD_CAPTURE_PEER`; o health check usa `WYD_CAPTURE_HEALTH_URL`.
        """
        listen = listen or os.environ.get("WYD_CAPTURE_LISTEN") or LISTEN_PADRAO
        peer = peer or os.environ.get("WYD_CAPTURE_PEER") or PEER_PADRAO
        efetiva_espera_s = ESPERA_READY_S if espera_ready_s is None else espera_ready_s
        cli = bin_dir / "wyd-captura.exe"
        ecap = bin_dir / "wyd-capture-endpoint.exe"
        if not cli.is_file():
            raise RuntimeError(f"CLI ausente: {cli}")
        if not ecap.is_file():
            raise RuntimeError(f"ECAP ausente: {ecap}")
        if not self._health_ok():
            raise RuntimeError(f"wyd-server nao respondeu em {self._health_url}")
        logs_dir.mkdir(parents=True, exist_ok=True)
        out_log = logs_dir / f"{session_id}.start.out.log"
        err_log = logs_dir / f"{session_id}.start.err.log"
        env = os.environ.copy()
        env["WYD_CAPTURE_SEM_CLIENTE_SECS"] = str(sem_cliente_secs)
        env["WYD_CAPTURE_MAX_SESSAO_SECS"] = str(max_sessao_secs)
        env["WYD_CAPTURE_OCIOSO_SECS"] = str(ocioso_secs)
        try:
            peer_ecap, tunel = preparar_peer_loopback(peer)
        except ValueError as exc:
            raise RuntimeError(str(exc)) from exc
        comando = [
            str(cli),
            "start",
            "--scenario",
            scenario,
            "--client",
            str(client_dir / "WYD.exe"),
            "--client-dir",
            str(client_dir),
            "--adapter",
            "serverlist-7662",
        ]
        if dois_canais:
            comando.append("--dois-canais")
        if canal2_host:
            comando.extend(["--canal2-host", canal2_host])
        comando.extend(
            [
                "--listen",
                listen,
                "--peer",
                peer_ecap,
                "--capture-root",
                str(capture_root),
                "--session-id",
                session_id,
                "--ecap",
                str(ecap),
                "--operator",
                operator,
            ]
        )
        saida = out_log.open("w", encoding="utf-8", errors="replace")
        erro = err_log.open("w", encoding="utf-8", errors="replace")
        try:
            processo = self._iniciar_processo(comando, saida, erro, client_dir, env)
        except OSError as exc:
            saida.close()
            erro.close()
            if tunel is not None:
                tunel.fechar()
            raise RuntimeError(f"falha ao iniciar wyd-captura: {exc}") from exc
        self._ativos[session_id] = (processo, saida, erro)
        if tunel is not None:
            self._tunels[session_id] = tunel
        session_dir = capture_root / session_id
        events = session_dir / "events.jsonl"
        dados_ready: dict[str, Any] | None = None
        limite = time.monotonic() + efetiva_espera_s
        while time.monotonic() < limite:
            time.sleep(INTERVALO_READY_S)
            dados_ready = self._ler_ready(events)
            if dados_ready is not None:
                break
            if processo.poll() is not None:
                texto = self._ler_log_inicio(err_log)
                self.finalizar_inicio(
                    SessaoCaptura(
                        session_id=session_id,
                        session_dir=str(session_dir),
                        capture_root=str(capture_root),
                    )
                )
                raise RuntimeError(
                    f"CLI start terminou sem ready (exit {processo.returncode}): {texto.strip()}"
                )
        if dados_ready is None:
            sessao = SessaoCaptura(
                session_id=session_id,
                session_dir=str(session_dir),
                capture_root=str(capture_root),
            )
            self.finalizar_inicio(sessao)
            raise RuntimeError(f"sessao nao ficou ready em {efetiva_espera_s:.0f}s: {session_id}")
        return SessaoCaptura(
            session_id=session_id,
            session_dir=str(session_dir),
            capture_root=str(capture_root),
            listen=str(dados_ready.get("listen", "")),
            control=str(dados_ready.get("control", "")),
        )

    @staticmethod
    def _ler_ready(events: Path) -> dict[str, Any] | None:
        if not events.is_file():
            return None
        try:
            texto = events.read_text(encoding="utf-8", errors="replace")
        except OSError:
            return None
        for linha in texto.splitlines():
            if not linha.strip():
                continue
            try:
                dados = json.loads(linha)
            except ValueError:
                continue
            if isinstance(dados, dict) and dados.get("event") == "ready":
                return dados
        return None

    @staticmethod
    def _ler_log_inicio(caminho: Path) -> str:
        try:
            return caminho.read_text(encoding="utf-8", errors="replace")
        except OSError:
            return ""

    def marcar(self, sessao: SessaoCaptura, nome: str, *, bin_dir: Path) -> None:
        """Registra uma marca de operador na captura (`Invoke-WydMarca`)."""
        cli = bin_dir / "wyd-captura.exe"
        codigo, saida, erro = self._executar(
            [
                str(cli),
                "mark",
                nome,
                "--capture-root",
                sessao.capture_root,
                "--session-id",
                sessao.session_id,
            ],
            10.0,
        )
        texto = f"{saida} {erro}".strip()
        if codigo != 0 or not self._marca_ok(saida):
            raise RuntimeError(f"falha ao marcar {nome} na captura (exit {codigo}): {texto}")

    @staticmethod
    def _marca_ok(saida: str) -> bool:
        for linha in saida.splitlines():
            try:
                dados = json.loads(linha)
            except ValueError:
                continue
            if isinstance(dados, dict) and dados.get("event") == "ok":
                return True
        return False

    def parar(
        self,
        executavel: Path,
        capture_root: Path,
        sessao: str,
        timeout_segundos: float,
    ) -> int:
        codigo, _saida, _erro = self._executar(
            [
                str(executavel),
                "stop",
                "--capture-root",
                str(capture_root),
                "--session-id",
                sessao,
            ],
            timeout_segundos,
        )
        return codigo

    def verificar(
        self,
        executavel: Path,
        capture_root: Path,
        sessao: str,
        timeout_segundos: float,
    ) -> int:
        codigo, _saida, _erro = self._executar(
            [
                str(executavel),
                "verify",
                "--capture-root",
                str(capture_root),
                "--session-id",
                sessao,
            ],
            timeout_segundos,
        )
        return codigo

    def restaurar(
        self,
        executavel: Path,
        capture_root: Path,
        sessao: str,
        timeout_segundos: float,
    ) -> int:
        codigo, _saida, _erro = self._executar(
            [
                str(executavel),
                "restore",
                "--capture-root",
                str(capture_root),
                "--session-id",
                sessao,
            ],
            timeout_segundos,
        )
        return codigo

    def finalizar_inicio(self, sessao: SessaoCaptura) -> None:
        """Espera o `start` terminar depois do ECAP sair; encerra se preciso."""
        tunel = self._tunels.pop(sessao.session_id, None)
        if tunel is not None:
            tunel.fechar()
        ativo = self._ativos.pop(sessao.session_id, None)
        if ativo is None:
            return
        processo, saida, erro = ativo
        try:
            processo.wait(timeout=5.0)
        except subprocess.TimeoutExpired:
            processo.terminate()
            try:
                processo.wait(timeout=2.0)
            except subprocess.TimeoutExpired:
                processo.kill()
                try:
                    processo.wait(timeout=2.0)
                except subprocess.TimeoutExpired:
                    return
        finally:
            saida.close()
            erro.close()
