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

recuperar() {
  if [[ "$script_rel" == "visibilidade/validar-dois-clientes.ps1" && -f "$destino_mnt/visibilidade/recuperar-visibilidade.ps1" ]]; then
    powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$script_rec_vis_win" >/dev/null 2>&1 || true
    return
  fi
  if [[ -f "$destino_mnt/comum/wyd-recuperar.ps1" ]]; then
    powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$script_recuperar_win" >/dev/null 2>&1 || true
  fi
}

powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$script_win" "$@" &
child=$!
trap 'kill "$child" 2>/dev/null || true; wait "$child" 2>/dev/null || true; recuperar; exit 130' INT
trap 'kill "$child" 2>/dev/null || true; wait "$child" 2>/dev/null || true; recuperar; exit 143' TERM
set +e
wait "$child"
status=$?
set -e
if [[ $status -ne 0 && "$script_rel" == "visibilidade/validar-dois-clientes.ps1" ]]; then
  recuperar
fi
exit "$status"
