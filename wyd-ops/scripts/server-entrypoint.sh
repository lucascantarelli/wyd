#!/bin/sh
# Entrada do `wyd-server`: prepara o arquivo de contas do login CPSock e inicia o binário.
#
# O arquivo tem uma linha `login:hash-argon2id` e nunca guarda a senha em claro. O hash é gerado
# pelo próprio binário (`--hash-senha`) a partir das variáveis do `.env`. Se o caminho já existe
# (por exemplo, um volume de desenvolvimento), ele é usado como está e não é sobrescrito.
set -eu

BIN="/usr/local/bin/wyd-server"
CONTAS="${WYD_SERVER_ACCOUNTS:-/tmp/wyd/contas.dev}"
USUARIO="${WYD_SERVER_LOGIN_USER:-}"
SENHA="${WYD_SERVER_LOGIN_PASSWORD:-}"

if [ -e "$CONTAS" ]; then
    if [ ! -s "$CONTAS" ]; then
        echo "event=fatal motivo=contas_vazias arquivo=$CONTAS" >&2
        exit 1
    fi
    echo "event=info motivo=contas_existentes arquivo=$CONTAS"
else
    if [ -z "$USUARIO" ] || [ -z "$SENHA" ]; then
        echo "event=fatal motivo=credencial_ausente variaveis=WYD_SERVER_LOGIN_USER,WYD_SERVER_LOGIN_PASSWORD" >&2
        exit 1
    fi
    case "$USUARIO" in
        *:*|*'
'*)
            echo "event=fatal motivo=usuario_invalido" >&2
            exit 1
            ;;
    esac
    mkdir -p "$(dirname "$CONTAS")"
    umask 077
    HASH=$(wyd-server --hash-senha "$SENHA")
    case "$HASH" in
        '$argon2id$'*)
            ;;
        *)
            echo "event=fatal motivo=hash_invalido" >&2
            exit 1
            ;;
    esac
    printf '%s:%s\n' "$USUARIO" "$HASH" > "$CONTAS.tmp"
    mv "$CONTAS.tmp" "$CONTAS"
    echo "event=info motivo=contas_geradas arquivo=$CONTAS usuario=$USUARIO"
fi

exec "$BIN" "$@"
