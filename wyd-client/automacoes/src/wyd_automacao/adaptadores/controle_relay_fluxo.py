"""Adaptador HTTP do controle do relay de Restart (sem proxy, sem shell)."""

from __future__ import annotations

import json
import urllib.error
import urllib.request

from wyd_automacao.portas.controle_relay_fluxo import ResultadoControleRelay


class ControleRelayHttp:
    """Implementa `ControleRelayFluxo` sobre o controle HTTP do relay."""

    def __init__(self, ctl_url: str) -> None:
        self._url = ctl_url.rstrip("/")

    def _get(self, url: str, timeout: float) -> tuple[int, str, str]:
        abertura = urllib.request.build_opener(urllib.request.ProxyHandler({}))
        try:
            with abertura.open(url, timeout=timeout) as resposta:
                return int(resposta.status), resposta.read().decode("utf-8", errors="replace"), ""
        except urllib.error.HTTPError as exc:
            return int(exc.code), "", str(exc)
        except (OSError, ValueError) as exc:
            return 0, "", str(exc)

    @staticmethod
    def _json(texto: str) -> dict[str, object]:
        try:
            dados = json.loads(texto)
        except ValueError:
            return {}
        return dados if isinstance(dados, dict) else {}

    def status(self) -> ResultadoControleRelay:
        codigo, corpo, erro = self._get(self._url + "/status", timeout=3.0)
        if codigo != 200:
            return ResultadoControleRelay(ok=False, erro=erro or f"http {codigo}")
        dados = self._json(corpo)
        return ResultadoControleRelay(
            ok=True,
            connection=bool(dados.get("connection")),
            conteudo=corpo,
        )

    def kill(self, client_id: int, dano: int = 999999) -> ResultadoControleRelay:
        url = f"{self._url}/kill?id={client_id}&damage={dano}"
        codigo, corpo, erro = self._get(url, timeout=8.0)
        if codigo != 200:
            return ResultadoControleRelay(ok=False, erro=erro or f"http {codigo}")
        dados = self._json(corpo)
        return ResultadoControleRelay(ok=bool(dados.get("ok")), conteudo=corpo)

    def applybonus(self, detail: int, target_id: int, client_id: int) -> ResultadoControleRelay:
        url = f"{self._url}/applybonus?detail={detail}&target={target_id}&client_id={client_id}"
        codigo, corpo, erro = self._get(url, timeout=8.0)
        if codigo != 200:
            return ResultadoControleRelay(ok=False, erro=erro or f"http {codigo}")
        dados = self._json(corpo)
        return ResultadoControleRelay(ok=bool(dados.get("ok")), conteudo=corpo)
