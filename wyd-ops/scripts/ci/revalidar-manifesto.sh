#!/usr/bin/env bash
# Revalida a assinatura do manifesto de um run de release, sem ler secret nenhum.
#
# Baixa o artefato `manifesto-e-launcher` (`manifest.json`, `manifest.json.sig`,
# `WYDLauncher.exe` e, no modo prova, `chave-de-prova.txt`), confere a assinatura com
# `wyd-manifest-sign verify` e procura a chave pública dentro do executável — as duas
# conferências que o job `manifesto-assinado` faz antes de publicar.
#
# A chave pública vem de `WYD_MANIFEST_PUBLIC_KEY` (a mesma *variable* que o executável
# embute) ou do `chave-de-prova.txt` que acompanha o artefato do modo prova. A privada
# nunca é lida: revalidar não precisa dela.
#
# Requer `gh` autenticado (`gh auth login`) para baixar o artefato e `cargo` para
# construir o verificador. `--binario` usa um `wyd-manifest-sign` já construído.
set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
ARTEFATO="manifesto-e-launcher"

uso() {
  cat <<'FIM'
uso: revalidar-manifesto.sh [--run <id>] [--dir <pasta>] [--binario <caminho>]

  --run <id>         run do release.yml a baixar (padrão: o último com success)
  --dir <pasta>      artefato já baixado; pula o download e a limpeza
  --binario <path>   `wyd-manifest-sign` já construído (padrão: cargo build)
  -h, --help         esta ajuda

Chave pública: `WYD_MANIFEST_PUBLIC_KEY` no ambiente ou, no artefato de prova,
`chave-de-prova.txt`. A *variable* do repositório tem o valor:
  gh variable get WYD_MANIFEST_PUBLIC_KEY --json value --jq .value
FIM
}

run=""
dir=""
binario=""
while [ $# -gt 0 ]; do
  case "$1" in
    --run)
      run="${2:?--run sem valor}"
      shift 2
      ;;
    --dir)
      dir="${2:?--dir sem valor}"
      shift 2
      ;;
    --binario)
      binario="${2:?--binario sem valor}"
      shift 2
      ;;
    -h | --help)
      uso
      exit 0
      ;;
    *)
      echo "argumento desconhecido: $1" >&2
      uso >&2
      exit 2
      ;;
  esac
done

if [ -z "$dir" ]; then
  command -v gh >/dev/null || {
    echo "gh ausente: instale o GitHub CLI e rode 'gh auth login'" >&2
    exit 1
  }
  if [ -z "$run" ]; then
    run="$(cd "$REPO_DIR" && gh run list --workflow release.yml --status success --limit 1 \
      --json databaseId --jq '.[0].databaseId')"
    if [ -z "$run" ]; then
      echo "nenhum run de release.yml com success; informe um com --run <id>" >&2
      exit 1
    fi
    echo "run: $run (último release.yml com success)"
  fi
  dir="$(mktemp -d)"
  trap 'rm -rf "$dir"' EXIT
  echo "baixando o artefato $ARTEFATO do run $run"
  (cd "$REPO_DIR" && gh run download "$run" --name "$ARTEFATO" --dir "$dir")
fi

for arquivo in manifest.json manifest.json.sig; do
  [ -f "$dir/$arquivo" ] || {
    echo "artefato sem $arquivo em $dir" >&2
    exit 1
  }
done

par="${WYD_MANIFEST_PUBLIC_KEY:-}"
origem="WYD_MANIFEST_PUBLIC_KEY"
if [ -z "$par" ] && [ -f "$dir/chave-de-prova.txt" ]; then
  par="$(sed -n 's/^WYD_MANIFEST_PUBLIC_KEY=//p' "$dir/chave-de-prova.txt" | tr -d '\r' | head -n1)"
  origem="chave-de-prova.txt do artefato"
fi
if [ -z "$par" ]; then
  uso >&2
  echo >&2
  echo "falta a chave pública: defina WYD_MANIFEST_PUBLIC_KEY ou use um artefato do modo prova," >&2
  echo "que traz chave-de-prova.txt." >&2
  exit 1
fi
hex="${par#*=}"
if [ -z "$hex" ] || [ "$hex" = "$par" ]; then
  echo "chave pública fora do formato key_id=hex: $par" >&2
  exit 1
fi

if [ -z "$binario" ]; then
  binario="${WYD_MANIFEST_SIGN:-}"
fi
if [ -z "$binario" ]; then
  echo "construindo o verificador (cargo build -p wyd-launcher --bin wyd-manifest-sign)"
  (cd "$REPO_DIR" && cargo build --quiet --locked -p wyd-launcher --bin wyd-manifest-sign)
  binario="$REPO_DIR/target/debug/wyd-manifest-sign"
  [ -f "$binario" ] || binario="$binario.exe"
fi
[ -f "$binario" ] || {
  echo "verificador não encontrado: $binario" >&2
  exit 1
}

echo "chave pública: $origem"
WYD_MANIFEST_PUBLIC_KEY="$par" "$binario" verify --dir "$dir"

exe="$dir/WYDLauncher.exe"
if [ -f "$exe" ]; then
  if grep -a -F -q -- "$hex" "$exe"; then
    echo "chave embutida em WYDLauncher.exe ($(wc -c <"$exe" | tr -d ' ') bytes)"
  else
    echo "a chave $hex não está embutida em $exe: o par e o executável não são do mesmo run" >&2
    exit 1
  fi
else
  echo "sem WYDLauncher.exe no artefato: assinatura conferida, chave não procurada"
fi

echo "revalidação concluída sem secret (chave de $origem)"
