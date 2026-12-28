#!/usr/bin/env bash
set -euo pipefail
cd /home/lucas/repositorios/wyd
u=$(grep -m1 '^WYD_DB_URL=' .env | cut -d= -f2-)
u=${u%$'\r'}
: "${u:?WYD_DB_URL ausente}"
export WYD_DB_URL_GAME="$u"
export WYD_SERVER_GROUP_ID=1
export WYD_SERVER_CHANNEL=2
export WYD_SERVER_CHANNEL_ROLE=normal
export WYD_SERVER_HEALTH_BIND=0.0.0.0:17102
export WYD_SERVER_CPSOCK_BIND=0.0.0.0:18282
export WYD_SERVER_GAME_BIND=127.0.0.1:17201
export WYD_SERVER_METRICS_BIND=127.0.0.1:19899
export WYD_SERVER_ACCOUNTS=/mnt/c/Users/Canta/AppData/Local/WYD/operacao/contas.dev
export WYD_SERVER_FEATURES=-control,-delivery
log=/mnt/c/Users/Canta/AppData/Local/WYD/automacoes/logs/wyd-server-dev.log
: > "$log"
exec ./target/debug/wyd-server >> "$log" 2>&1
