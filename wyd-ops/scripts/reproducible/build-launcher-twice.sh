#!/usr/bin/env bash
# Verifica reprodutibilidade do build do launcher (item 8 da missão): compila
# `wyd-launcher-ui` duas vezes e compara o SHA-256 do executável.
#
# As flags determinísticas (`--remap-path-prefix /=/` e `SOURCE_DATE_EPOCH=0`) são de
# `.cargo/config.toml`, não deste script: exportar `RUSTFLAGS` aqui mudava a impressão
# digital do cargo e forçava recompilar as 328 dependências a cada execução.
#
# Sai com 0 apenas se os dois hashes forem idênticos. Sai com 1 também quando
# `cargo clean -p ... --release` não remove o executável: sem a remoção, a segunda build
# não recompila nada e os dois hashes sempre batem — a checagem mentiria.
set -euo pipefail
export MSYS_NO_PATHCONV=1

CRATE="wyd-launcher-ui"
EXE="target/release/WYDLauncher.exe"

hash_do_exe() {
    sha256sum "$EXE" | awk '{print $1}'
}

echo "repro: primeira build"
cargo build -p "$CRATE" --release --locked
[ -f "$EXE" ] || { echo "repro: FALHA — $EXE não foi gerado" >&2; exit 1; }
HASH1=$(hash_do_exe)
echo "repro: hash1=$HASH1"

echo "repro: segunda build (cargo clean -p --release)"
# `--release` é obrigatório: sem ele o cargo limpa só `target/debug` e a segunda build
# termina em menos de 1 s sem recompilar nada (medido no run 48319009659).
cargo clean -p "$CRATE" --release
if [ -f "$EXE" ]; then
    echo "repro: FALHA — o clean não removeu $EXE; a segunda build não provaria nada" >&2
    exit 1
fi
cargo build -p "$CRATE" --release --locked
HASH2=$(hash_do_exe)
echo "repro: hash2=$HASH2"

if [ "$HASH1" != "$HASH2" ]; then
    echo "repro: FALHA — builds não reproduzíveis ($HASH1 != $HASH2)" >&2
    exit 1
fi

echo "repro: OK — builds reproduzíveis (sha256=$HASH1)"
