#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"
chmod +x ./SnowstrikeServer.x86_64
PORT="${PORT:-28998}"
MODE="${MODE:-3}"
MAP="${MAP:-0}"
BOTS="${BOTS:-0}"
exec ./SnowstrikeServer.x86_64 -- --port "$PORT" --mode "$MODE" --map "$MAP" --bots "$BOTS" --host-first-client
