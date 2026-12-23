#!/usr/bin/env bash
# executar.sh - executa um script .ps1 oficial das automacoes do cliente no Windows.
#
# O PowerShell 5.1 do Windows nao le caminhos UNC do WSL (\\wsl.localhost\...).
# Por isso este wrapper copia os scripts para uma pasta local do Windows
# (%LOCALAPPDATA%\WYD\automacoes\bin) e chama o powershell.exe de la.
#
# Uso (dentro do WSL, na raiz do repo ou de qualquer lugar):
#   bash wyd-client/automacoes/client/executar.sh login/fluxo-login.ps1
#   bash wyd-client/automacoes/client/executar.sh login/testes-login.ps1
#
# Variavel opcional: WYD_AUTOMACOES_WIN (caminho Windows/mnt da pasta de staging).

set -euo pipefail

origem="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

if [[ $# -lt 1 ]]; then
  echo "uso: $0 <caminho-relativo.ps1> [argumentos...]" >&2
  exit 2
fi

script_rel="$1"
shift

case "$script_rel" in
  /*|*..*) echo "script invalido: $script_rel" >&2; exit 2 ;;
esac
if [[ ! -f "$origem/$script_rel" ]]; then
  echo "script nao encontrado: $origem/$script_rel" >&2
  exit 2
fi

destino_mnt="${WYD_AUTOMACOES_WIN:-/mnt/c/Users/Canta/AppData/Local/WYD/automacoes/bin}"

# Copia os scripts oficiais (somente .ps1) preservando a estrutura.
find "$origem" -type f -name '*.ps1' | while read -r arquivo; do
  rel="${arquivo#"$origem"/}"
  pasta="$(dirname "$destino_mnt/$rel")"
  mkdir -p "$pasta"
  cp "$arquivo" "$destino_mnt/$rel"
done

script_win="$(wslpath -w "$destino_mnt/$script_rel")"
script_recuperar_win="$(wslpath -w "$destino_mnt/comum/wyd-recuperar.ps1")"
script_rec_vis_win="$(wslpath -w "$destino_mnt/visibilidade/recuperar-visibilidade.ps1")"
script_rec_restart_win="$(wslpath -w "$destino_mnt/restart/recuperar-restart.ps1")"
relay_pid=""
relay_iniciado=0
relay_pidfile="/tmp/relay-restart.pid"
relay_log="/tmp/relay-restart.log"

parar_relay() {
  if [[ "$relay_iniciado" -eq 1 && -n "$relay_pid" ]]; then
    kill "$relay_pid" 2>/dev/null || true
    wait "$relay_pid" 2>/dev/null || true
  fi
  if [[ "$relay_iniciado" -eq 1 && -f "$relay_pidfile" ]]; then
    rm -f "$relay_pidfile"
  fi
}

iniciar_relay_se_preciso() {
  [[ "$script_rel" == "restart/validar-restart.ps1" ]] || return 0
  touch "$relay_log" 2>/dev/null || true
  if curl -fsS --max-time 2 http://127.0.0.1:18291/status >/dev/null 2>&1; then
    return 0
  fi
  if [[ -f "$relay_pidfile" ]]; then
    local pid_antigo=""
    pid_antigo="$(cat "$relay_pidfile" 2>/dev/null || true)"
    if [[ -n "$pid_antigo" ]] && ! kill -0 "$pid_antigo" 2>/dev/null; then
      rm -f "$relay_pidfile"
    fi
  fi
  if [[ ! -f "$relay_pidfile" ]]; then
    if [[ ! -f "$origem/restart/relay_restart.py" ]]; then
      echo "relay ausente: $origem/restart/relay_restart.py" >&2
      return 1
    fi
    python3 "$origem/restart/relay_restart.py" --listen-host 127.0.0.1 --listen-port 18290 --peer-host 127.0.0.1 --peer-port 18282 --ctl-port 18291 >>"$relay_log" 2>&1 &
    relay_pid=$!
    relay_iniciado=1
    echo "$relay_pid" > "$relay_pidfile"
    local tent=0
    while [[ $tent -lt 20 ]]; do
      if curl -fsS --max-time 1 http://127.0.0.1:18291/status >/dev/null 2>&1; then
        return 0
      fi
      sleep 0.25
      tent=$((tent + 1))
    done
    echo "relay nao respondeu em http://127.0.0.1:18291/status" >&2
    parar_relay
    return 1
  fi
  return 0
}

recuperar() {
  if [[ "$script_rel" == "visibilidade/validar-dois-clientes.ps1" && -f "$destino_mnt/visibilidade/recuperar-visibilidade.ps1" ]]; then
    powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$script_rec_vis_win" >/dev/null 2>&1 || true
    return
  fi
  if [[ "$script_rel" == "restart/validar-restart.ps1" && -f "$destino_mnt/restart/recuperar-restart.ps1" ]]; then
    powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$script_rec_restart_win" >/dev/null 2>&1 || true
    return
  fi
  if [[ -f "$destino_mnt/comum/wyd-recuperar.ps1" ]]; then
    powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$script_recuperar_win" >/dev/null 2>&1 || true
  fi
}

if ! iniciar_relay_se_preciso; then
  parar_relay
  exit 2
fi

powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$script_win" "$@" &
child=$!
trap 'kill "$child" 2>/dev/null || true; wait "$child" 2>/dev/null || true; recuperar; parar_relay; exit 130' INT
trap 'kill "$child" 2>/dev/null || true; wait "$child" 2>/dev/null || true; recuperar; parar_relay; exit 143' TERM
set +e
wait "$child"
status=$?
set -e
if [[ $status -ne 0 && "$script_rel" == "visibilidade/validar-dois-clientes.ps1" ]]; then
  recuperar
fi
if [[ $status -ne 0 && "$script_rel" == "restart/validar-restart.ps1" ]]; then
  if [[ -f "$destino_mnt/restart/recuperar-restart.ps1" ]]; then
    recuperar
  fi
fi
parar_relay
exit "$status"
