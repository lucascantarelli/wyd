#!/usr/bin/env bash
set -u
mkdir -p /mnt/d/wyd-build/target/fsprobe/sub
date > /mnt/d/wyd-build/target/fsprobe/sub/file
for i in 1 2 3 4 5 6; do
  sleep 5
  if [ -f /mnt/d/wyd-build/target/fsprobe/sub/file ]; then echo "t$i alive"; else echo "t$i GONE"; fi
done
ls -la /mnt/d/wyd-build/target | head -n 20
ls /mnt/d/wyd-build/target/debug/build | wc -l
stat /mnt/d/wyd-build/target/debug/build/syn 2>&1 | head -n 5
