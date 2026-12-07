#!/usr/bin/env bash
# Análise semântica dos scripts de `wyd-ops/scripts/ci/` — `bash -n` só vê sintaxe, e estes
# scripts criam papéis, aplicam a série e orquestram o E2E.
#
# Usa o `shellcheck` do PATH quando existe; senão roda a mesma versão fixa em Docker, por
# digest, para o resultado não depender do host (mesmo arranjo do `actionlint` no CI).
# Dono da imagem: este arquivo. O pre-commit e o job `scripts` chamam este script.
#
# Uso: bash wyd-ops/scripts/ci/shellcheck.sh    (de qualquer cwd)
set -euo pipefail

# Git Bash converte `/mnt` em caminho Windows antes de chamar o `docker`.
export MSYS_NO_PATHCONV=1

RAIZ="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$RAIZ"

IMAGEM="koalaman/shellcheck:v0.10.0@sha256:2097951f02e735b613f4a34de20c40f937a6c8f18ecb170612c88c34517221fb"
ARQUIVOS=(wyd-ops/scripts/ci/*.sh)

if command -v shellcheck >/dev/null 2>&1; then
  shellcheck "${ARQUIVOS[@]}"
else
  docker run --rm -v "$RAIZ:/mnt:ro" -w /mnt "$IMAGEM" "${ARQUIVOS[@]}"
fi
