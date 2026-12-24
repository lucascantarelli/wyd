"""Adaptador de pidfile/parada do relay: local no POSIX, WSL no Windows."""

from __future__ import annotations

import os
import subprocess
from dataclasses import dataclass
from pathlib import Path

from wyd_automacao.aplicacao.relay import consultar_pidfile, parar_relay
from wyd_automacao.dominio.recuperacao import PidfileRelay
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.processo import Processos
from wyd_automacao.portas.relogio import Relogio

SCRIPT_CONSULTAR_RELAY = """
p=$(head -n 1 "$1" 2>/dev/null | tr -d '[:space:]' || true)
presente=0
pid=0
vivo=0
if [ -f "$1" ]; then
  presente=1
  case "$p" in
    ''|*[!0-9]*) ;;
    *)
      if [ "$p" -gt 0 ]; then
        pid=$p
        if kill -0 "$p" 2>/dev/null; then
          estado=$(ps -p "$p" -o stat= 2>/dev/null | tr -d '[:space:]' || true)
          case "$estado" in
            Z*) ;;
            *)
              args=$(ps -p "$p" -o args= 2>/dev/null || true)
              case "$args" in
                *relay_restart.py*|*wyd_automacao*relay*|*wyd-automacao*relay*) vivo=1 ;;
              esac
              ;;
          esac
        fi
      fi
      ;;
  esac
fi
printf '%s %s %s\\n' "$presente" "$pid" "$vivo"
"""

SCRIPT_PARAR_RELAY = """
p=$(head -n 1 "$1" 2>/dev/null | tr -d '[:space:]' || true)
parece=0
if [ -f "$1" ] && [ -n "$p" ]; then
  case "$p" in
    *[!0-9]*) p='' ;;
    *) if [ "$p" -le 0 ]; then p=''; fi ;;
  esac
fi
vivo() {
  kill -0 "$p" 2>/dev/null || return 1
  estado=$(ps -p "$p" -o stat= 2>/dev/null | tr -d '[:space:]' || true)
  case "$estado" in
    Z*) return 1 ;;
  esac
  return 0
}
if [ -n "$p" ] && vivo; then
  args=$(ps -p "$p" -o args= 2>/dev/null || true)
  case "$args" in
    *relay_restart.py*|*wyd_automacao*relay*|*wyd-automacao*relay*)
      parece=1
      kill "$p" 2>/dev/null || true
      i=0
      while [ "$i" -lt 40 ] && vivo; do
        sleep 0.1
        i=$((i + 1))
      done
      ;;
  esac
fi
if [ "$parece" -eq 1 ] && vivo; then
  echo falhou
else
  rm -f "$1"
  echo ok
fi
"""


def caminho_wsl(pidfile: Path) -> str:
    """Converte o pidfile Windows/relativo para o caminho visto pelo WSL."""
    texto = str(pidfile).replace("\\", "/")
    if len(texto) >= 2 and texto[1] == ":":
        return f"/mnt/{texto[0].lower()}{texto[2:]}"
    if not texto.startswith("/"):
        return "/" + texto
    return texto


def _executar_wsl(script: str, pidfile: Path, timeout: float = 15.0) -> str | None:
    comando = ["wsl.exe", "-e", "sh", "-c", script, "sh", caminho_wsl(pidfile)]
    try:
        resultado = subprocess.run(  # noqa: S603
            comando,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=timeout,
            check=False,
        )
    except OSError, subprocess.TimeoutExpired:
        return None
    if resultado.returncode != 0:
        return None
    return resultado.stdout


def _interpretar_consulta(saida: str | None, caminho: str) -> PidfileRelay:
    if not saida:
        return PidfileRelay(caminho, False, None, False)
    linhas = [linha.strip() for linha in saida.splitlines() if linha.strip()]
    if not linhas:
        return PidfileRelay(caminho, False, None, False)
    partes = linhas[-1].split()
    if len(partes) != 3:
        return PidfileRelay(caminho, False, None, False)
    presente = partes[0] == "1"
    pid = int(partes[1]) if partes[1].isdigit() else 0
    vivo = partes[2] == "1"
    return PidfileRelay(caminho, presente, pid if pid > 0 else None, vivo)


@dataclass(frozen=True, slots=True)
class ControleRelaySistema:
    """Implementacao de `ControleRelay` para a CLI e a recuperacao."""

    arquivos: Arquivos
    processos: Processos
    relogio: Relogio
    usar_wsl: bool | None = None

    def _no_wsl(self) -> bool:
        return os.name == "nt" if self.usar_wsl is None else self.usar_wsl

    def consultar_pidfile(self, pidfile: Path) -> PidfileRelay:
        if not self._no_wsl():
            return consultar_pidfile(pidfile, arquivos=self.arquivos, processos=self.processos)
        caminho = caminho_wsl(pidfile)
        return _interpretar_consulta(_executar_wsl(SCRIPT_CONSULTAR_RELAY, pidfile), caminho)

    def parar(self, pidfile: Path) -> bool:
        if not self._no_wsl():
            return parar_relay(
                pidfile,
                arquivos=self.arquivos,
                processos=self.processos,
                relogio=self.relogio,
            )
        saida = _executar_wsl(SCRIPT_PARAR_RELAY, pidfile)
        if not saida:
            return False
        linhas = [linha.strip() for linha in saida.splitlines() if linha.strip()]
        return bool(linhas) and linhas[-1] == "ok"
