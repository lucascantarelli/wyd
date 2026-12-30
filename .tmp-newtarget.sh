#!/usr/bin/env bash
set -u
cd /home/lucas/repositorios/wyd
export CARGO_TARGET_DIR=/mnt/d/wyd-build2/target
mkdir -p "$CARGO_TARGET_DIR"
echo "START $(date)" > /mnt/d/wyd-build2/probe.txt
for i in 1 2 3 4 5 6 7 8 9 10; do
  sleep 10
  if [ -d "$CARGO_TARGET_DIR/debug" ]; then echo "t$i debug exists"; else echo "t$i debug missing"; fi
done
cargo test -p wyd-protocol --locked -- --test-threads=1
RC=$?
echo "PROTOCOL_RC=$RC"
date >> /mnt/d/wyd-build2/probe.txt
