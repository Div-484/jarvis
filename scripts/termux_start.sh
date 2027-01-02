#!/usr/bin/env bash
# One-command offline launcher for JARVIS on Android Termux.
# Reuses already-downloaded ~/jarvis/models/Qwen3.5-0.8B-Q4_K_M.gguf (zero re-download).
set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MODEL_PATH="${JARVIS_MODEL_PATH:-$REPO_DIR/models/Qwen3.5-0.8B-Q4_K_M.gguf}"
LOG_DIR="$REPO_DIR/logs"
mkdir -p "$LOG_DIR"

export JARVIS_LLM_TOKEN="${JARVIS_LLM_TOKEN:-jarvis-local-test}"
SERVER_PID=""

cleanup() {
  if [[ -n "$SERVER_PID" ]] && kill -0 "$SERVER_PID" 2>/dev/null; then
    echo "Stopping llama-server (PID $SERVER_PID) to save battery & RAM..."
    kill "$SERVER_PID" 2>/dev/null || true
    wait "$SERVER_PID" 2>/dev/null || true
  fi
}
trap cleanup EXIT INT TERM

if [[ -f "$MODEL_PATH" ]] && command -v llama-server >/dev/null 2>&1; then
  echo "Starting local llama-server on 127.0.0.1:8080 (ctx=2048, threads=4)..."
  llama-server \
    --model "$MODEL_PATH" \
    --host 127.0.0.1 \
    --port 8080 \
    -c 2048 \
    -t 4 \
    --api-key "$JARVIS_LLM_TOKEN" \
    > "$LOG_DIR/llama.log" 2>&1 &
  SERVER_PID=$!

  for i in $(seq 1 20); do
    if ! kill -0 "$SERVER_PID" 2>/dev/null; then
      echo "WARNING: llama-server exited early. Last log lines:" >&2
      tail -n 10 "$LOG_DIR/llama.log" >&2 || true
      echo "Tip on Termux: run 'pkg upgrade -y libc++' if you see a linker symbol error." >&2
      SERVER_PID=""
      break
    fi
    if curl -fsS -H "Authorization: Bearer $JARVIS_LLM_TOKEN" http://127.0.0.1:8080/health >/dev/null 2>&1; then
      echo "llama-server ready (PID $SERVER_PID)."
      break
    fi
    sleep 1
  done
else
  echo "Note: model or llama-server missing; starting deterministic offline fast-path mode."
fi

cd "$REPO_DIR"
python -m jarvis_cli --tier tier_0
