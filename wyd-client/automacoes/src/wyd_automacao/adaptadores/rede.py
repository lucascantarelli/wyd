"""Adaptador de rede local: TCP e HTTP sem proxy (pre-voo dos fluxos)."""

from __future__ import annotations

import json
import socket
import subprocess
import urllib.error
import urllib.request
from typing import cast
from urllib.parse import SplitResult, urlsplit, urlunsplit

from wyd_automacao.portas.canais import RespostaPortal


def _url_permitida(url: str) -> bool:
    parsed = urlsplit(url)
    if parsed.scheme == "https":
        return True
    if parsed.scheme != "http":
        return False
    return parsed.hostname in ("127.0.0.1", "localhost", "::1")


def _host_loopback(parsed: SplitResult) -> bool:
    return parsed.hostname in ("127.0.0.1", "localhost", "::1")


def _url_com_host(url: str, host: str) -> str:
    parsed = urlsplit(url)
    porta = f":{parsed.port}" if parsed.port is not None else ""
    return urlunsplit((parsed.scheme, host + porta, parsed.path, parsed.query, parsed.fragment))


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

    def _baixar_json(self, url: str, timeout_s: float) -> dict[str, object]:
        abertura = urllib.request.build_opener(urllib.request.ProxyHandler({}))
        try:
            with abertura.open(url, timeout=timeout_s) as resposta:
                if int(resposta.status) != 200:
                    raise RuntimeError(f"HTTP {resposta.status} em {url}")
                corpo = resposta.read().decode("utf-8")
        except (OSError, ValueError, urllib.error.HTTPError) as exc:
            raise RuntimeError(f"falha ao consultar {url}: {exc}") from exc
        try:
            dados = json.loads(corpo)
        except ValueError as exc:
            raise RuntimeError(f"JSON invalido de {url}: {exc}") from exc
        if not isinstance(dados, dict):
            raise RuntimeError(f"JSON de {url} nao e objeto")
        return cast(dict[str, object], dados)

    def _ipv4_wsl(self) -> str | None:
        _ = (self,)
        comando = [
            "wsl.exe",
            "-e",
            "bash",
            "-lc",
            "ip -4 -o addr show eth0 | awk '{print $4}' | cut -d/ -f1",
        ]
        try:
            resultado = subprocess.run(  # noqa: S603
                comando,
                capture_output=True,
                text=True,
                check=False,
                encoding="utf-8",
                errors="replace",
                timeout=3.0,
            )
        except (OSError, subprocess.TimeoutExpired):
            return None
        if resultado.returncode != 0:
            return None
        for linha in resultado.stdout.splitlines():
            texto = linha.strip()
            partes = texto.split(".")
            if len(partes) == 4 and all(
                parte.isdigit() and 0 <= int(parte) <= 255 for parte in partes
            ):
                return texto
        return None

    def obter(self, url: str, timeout_s: float = 5.0) -> RespostaPortal:
        """Consulta a lista de canais como o launcher, com queda para o IP do WSL."""
        if not _url_permitida(url):
            raise RuntimeError(f"url de canais recusada (esperado https ou loopback): {url}")
        parsed = urlsplit(url)
        try:
            dados = self._baixar_json(url, timeout_s)
            return RespostaPortal(dados, url)
        except RuntimeError:
            if parsed.scheme != "http" or not _host_loopback(parsed):
                raise
            ip = self._ipv4_wsl()
            if ip is None:
                raise
            alternativa = _url_com_host(url, ip)
            dados = self._baixar_json(alternativa, timeout_s)
            return RespostaPortal(dados, alternativa)
