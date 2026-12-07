#!/usr/bin/env bash
# Verifica reprodutibilidade do build do launcher (item 8 da missão): compila
# `wyd-launcher-ui` duas vezes com ambiente determinístico e compara o SHA-256.
# Sai com 0 apenas se os dois hashes forem idênticos.
set -euo pipefail
export MSYS_NO_PATHCONV=1

export SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-0}"
export RUSTFLAGS="${RUSTFLAGS:---remap-path-prefix=/=/}"

CRATE="wyd-launcher-ui"
EXE="target/release/WYDLauncher.exe"

limpar() {
    cargo clean -p "$CRATE" >/dev/null 2>&1 || true
}
trap limpar EXIT

echo "repro: primeira build"
cargo build -p "$CRATE" --release --locked
HASH1=$(sha256sum "$EXE" | awk '{print $1}')
echo "repro: hash1=$HASH1"

echo "repro: segunda build (clean)"
cargo clean -p "$CRATE" >/dev/null
cargo build -p "$CRATE" --release --locked
HASH2=$(sha256sum "$EXE" | awk '{print $1}')
echo "repro: hash2=$HASH2"

if [ "$HASH1" != "$HASH2" ]; then
    echo "repro: FALHA — builds não reproduzíveis ($HASH1 != $HASH2)" >&2
    exit 1
fi

echo "repro: OK — builds reproduzíveis (sha256=$HASH1)"
