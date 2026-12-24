#!/usr/bin/env bash
# executar.sh - executa um script .ps1 oficial das automacoes do cliente no Windows.
#
# O PowerShell 5.1 do Windows nao le caminhos UNC do WSL (\\wsl.localhost\...).
# Por isso este wrapper copia os scripts para uma pasta local do Windows
# (%LOCALAPPDATA%\WYD\automacoes\bin) e chama o powershell.exe de la.
#
# Executor (WYD_AUTOMACAO_EXECUTOR):
#   ps1    - scripts .ps1 legados (padrao dos fluxos ainda nao cortados)
#   python - executor Python (corte F6 do login/fluxo-login.ps1; padrao dele)
#   sombra - roda o .ps1 e um observador Python passivo no Windows; exige
#            WYD_AUTOMACAO_PYTHON com o python.exe do extra windows
#
# Uso (dentro do WSL, na raiz do repo ou de qualquer lugar):
#   bash wyd-client/automacoes/client/executar.sh login/fluxo-login.ps1
#   bash wyd-client/automacoes/client/executar.sh login/testes-login.ps1
#   WYD_AUTOMACAO_EXECUTOR=ps1 bash wyd-client/automacoes/client/executar.sh login/fluxo-login.ps1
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

executor="${WYD_AUTOMACAO_EXECUTOR:-}"
if [[ -z "$executor" ]]; then
  if [[ "$script_rel" == "login/fluxo-login.ps1" ]]; then
    executor="python"
  else
    executor="ps1"
  fi
fi
case "$executor" in
  ps1|python|sombra) ;;
  *) echo "executor invalido: $executor (use ps1, python ou sombra)" >&2; exit 2 ;;
esac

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
sombra_pid=""
sombra_saida=""
child=""

para_win() {
  local valor="$1"
  if [[ "$valor" =~ ^[A-Za-z]: ]]; then
    printf '%s' "$valor"
  else
    wslpath -w "$valor"
  fi
}

resolver_python_win() {
  if [[ -z "${WYD_AUTOMACAO_PYTHON:-}" ]]; then
    echo "defina WYD_AUTOMACAO_PYTHON com o python.exe do Windows (extra windows instalado)" >&2
    exit 2
  fi
  python_win="${WYD_AUTOMACAO_PYTHON}"
  if [[ "$python_win" =~ ^[A-Za-z]: ]]; then
    python_win="$(wslpath -u "$python_win")"
  fi
  if [[ ! -x "$python_win" ]]; then
    echo "python do Windows nao encontrado ou sem permissao: ${WYD_AUTOMACAO_PYTHON}" >&2
    exit 2
  fi
  python_dir="$(dirname "$python_win")"
}

client_win_padrao() {
  para_win "${WYD_CLIENTE_DIR:-D:\\wyd-client\\client}"
}

parar_sombra() {
  local espera="${1:-20}"
  if [[ -z "$sombra_pid" ]]; then return 0; fi
  if [[ -n "$sombra_saida" ]]; then
    printf 'parar\n' > "$sombra_saida/parar" 2>/dev/null || true
  fi
  local tent=0
  local limite=$((espera * 5))
  while kill -0 "$sombra_pid" 2>/dev/null && [[ $tent -lt $limite ]]; do
    sleep 0.2
    tent=$((tent + 1))
  done
  if kill -0 "$sombra_pid" 2>/dev/null; then
    kill "$sombra_pid" 2>/dev/null || true
  fi
  wait "$sombra_pid" 2>/dev/null || true
  sombra_pid=""
}

iniciar_sombra() {
  resolver_python_win
  local win_local local_wsl carimbo saida_win parada_win client_win
  win_local="$(powershell.exe -NoProfile -Command '[Environment]::GetFolderPath("LocalApplicationData")' 2>/dev/null | tr -d '\r')"
  if [[ -z "$win_local" ]]; then
    echo "nao foi possivel resolver LocalApplicationData do Windows" >&2
    exit 2
  fi
  local_wsl="$(wslpath -u "$win_local")"
  carimbo="$(date +%Y%m%d-%H%M%S)"
  sombra_saida="$local_wsl/WYD/automacoes/evidencias/sombra-$carimbo"
  mkdir -p "$sombra_saida"
  saida_win="$(wslpath -w "$sombra_saida")"
  parada_win="$(wslpath -w "$sombra_saida/parar")"
  client_win="$(client_win_padrao)"
  (
    cd "$python_dir" && exec "$python_win" -m wyd_automacao sombra observar \
      --client-dir "$client_win" --saida "$saida_win" --parada "$parada_win" --json
  ) > "$sombra_saida/sombra.out.log" 2> "$sombra_saida/sombra.err.log" &
  sombra_pid=$!
}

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
  local recuperar_mnt="$destino_mnt/comum/wyd-recuperar.ps1"
  local recuperar_win="$script_recuperar_win"
  if [[ "$script_rel" == "visibilidade/validar-dois-clientes.ps1" && -f "$destino_mnt/visibilidade/recuperar-visibilidade.ps1" ]]; then
    recuperar_mnt="$destino_mnt/visibilidade/recuperar-visibilidade.ps1"
    recuperar_win="$script_rec_vis_win"
  elif [[ "$script_rel" == "restart/validar-restart.ps1" && -f "$destino_mnt/restart/recuperar-restart.ps1" ]]; then
    recuperar_mnt="$destino_mnt/restart/recuperar-restart.ps1"
    recuperar_win="$script_rec_restart_win"
  fi
  if [[ -f "$recuperar_mnt" ]]; then
    powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$recuperar_win" >/dev/null 2>&1 || true
  fi
}

interromper() {
  local codigo="$1"
  if [[ -n "$child" ]]; then
    kill "$child" 2>/dev/null || true
    wait "$child" 2>/dev/null || true
  fi
  parar_sombra 2
  recuperar
  parar_relay
  exit "$codigo"
}
trap 'interromper 130' INT
trap 'interromper 143' TERM

if [[ "$executor" == "python" ]]; then
  if [[ "$script_rel" != "login/fluxo-login.ps1" ]]; then
    echo "fluxo sem equivalente Python: $script_rel (use WYD_AUTOMACAO_EXECUTOR=ps1)" >&2
    exit 2
  fi
  resolver_python_win
  client_win="$(client_win_padrao)"
  args_py=("login" "fluxo" "--client-dir" "$client_win")
  while [[ $# -gt 0 ]]; do
    nome_param="${1,,}"
    case "$nome_param" in
      -ate)
        [[ $# -ge 2 ]] || { echo "argumento ausente para $1" >&2; exit 2; }
        args_py+=("--ate" "${2,,}"); shift 2 ;;
      -sessionid)
        [[ $# -ge 2 ]] || { echo "argumento ausente para $1" >&2; exit 2; }
        args_py+=("--sessao" "$2"); shift 2 ;;
      -scenario)
        [[ $# -ge 2 ]] || { echo "argumento ausente para $1" >&2; exit 2; }
        args_py+=("--scenario" "$2"); shift 2 ;;
      -captureroot)
        [[ $# -ge 2 ]] || { echo "argumento ausente para $1" >&2; exit 2; }
        args_py+=("--capture-root" "$(para_win "$2")"); shift 2 ;;
      -evidenciasdir)
        [[ $# -ge 2 ]] || { echo "argumento ausente para $1" >&2; exit 2; }
        args_py+=("--evidencias-dir" "$(para_win "$2")"); shift 2 ;;
      -semsalvarevidencias)
        args_py+=("--sem-salvar-evidencias"); shift ;;
      -usuario|-senha|-pin)
        echo "credenciais por parametro nao sao aceitas no executor Python; use .env/ambiente" >&2
        exit 2 ;;
      *)
        echo "argumento nao suportado no executor Python: $1" >&2
        exit 2 ;;
    esac
  done
  (
    cd "$python_dir" && exec "$python_win" -m wyd_automacao "${args_py[@]}"
  ) &
  child=$!
  set +e
  wait "$child"
  status=$?
  set -e
  child=""
  exit "$status"
fi

if ! iniciar_relay_se_preciso; then
  parar_sombra 2
  parar_relay
  exit 2
fi

if [[ "$executor" == "sombra" ]]; then
  iniciar_sombra
fi

powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$script_win" "$@" &
child=$!
set +e
wait "$child"
status=$?
set -e
child=""
if [[ $status -ne 0 && ("$script_rel" == "visibilidade/validar-dois-clientes.ps1" || "$script_rel" == "restart/validar-restart.ps1") ]]; then
  recuperar
fi
if [[ "$executor" == "sombra" ]]; then
  parar_sombra 20
  if [[ -n "$sombra_saida" ]]; then
    echo "SOMBRA $sombra_saida"
  fi
fi
parar_relay
exit "$status"
