#!/usr/bin/env bash
# Gera material de desenvolvimento para o mTLS do controle admin -> server (ADR-OPS-0022).
#
# Uso: wyd-ops/scripts/ca/gerar.sh [destino]   (padrão: <raiz do repositório>/.certs)
#
# Saída: ca.key, ca.crt, server.key, server.crt, client.key, client.crt.
# O diretório `.certs/` está no .gitignore e nunca deve ser versionado.
# Material de DEV: as chaves ficam legíveis pelo uid do container (0644) para o bind mount
# read-only funcionar sem ajustar o usuário da imagem. Em produção use segredo do ambiente.
# A `ca.key` fica 0600 e NÃO é montada nos containers.
set -euo pipefail

RAIZ="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
DESTINO="${1:-$RAIZ/.certs}"

if ! command -v openssl >/dev/null 2>&1; then
  echo "erro: openssl nao encontrado" >&2
  exit 1
fi

mkdir -p "$DESTINO"
cd "$DESTINO"
umask 077

openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out ca.key 2>/dev/null
openssl req -x509 -new -key ca.key -sha256 -days 3650 \
  -subj "/CN=WYD Dev Internal CA" \
  -addext "basicConstraints=critical,CA:TRUE,pathlen:0" \
  -addext "keyUsage=critical,keyCertSign,cRLSign" \
  -out ca.crt 2>/dev/null

openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out server.key 2>/dev/null
openssl req -new -key server.key -subj "/CN=wyd-server-control" -out server.csr 2>/dev/null
cat >server.ext <<'EOF'
basicConstraints=CA:FALSE
keyUsage=critical,digitalSignature
extendedKeyUsage=serverAuth
subjectAltName=DNS:server-canal-1,DNS:server-canal-2,DNS:localhost,IP:127.0.0.1,IP:127.0.0.2
EOF
openssl x509 -req -in server.csr -CA ca.crt -CAkey ca.key -CAcreateserial \
  -out server.crt -days 825 -sha256 -extfile server.ext 2>/dev/null

openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out client.key 2>/dev/null
openssl req -new -key client.key -subj "/CN=wyd-admin" -out client.csr 2>/dev/null
cat >client.ext <<'EOF'
basicConstraints=CA:FALSE
keyUsage=critical,digitalSignature
extendedKeyUsage=clientAuth
EOF
openssl x509 -req -in client.csr -CA ca.crt -CAkey ca.key -CAcreateserial \
  -out client.crt -days 825 -sha256 -extfile client.ext 2>/dev/null

rm -f server.csr server.ext client.csr client.ext ca.srl
chmod 600 ca.key
chmod 644 ca.crt server.crt server.key client.crt client.key

echo "material de desenvolvimento gerado em $DESTINO"
echo "arquivos: ca.crt server.crt server.key client.crt client.key (ca.key fica 0600 e nao e montada)"
