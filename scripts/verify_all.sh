#!/usr/bin/env bash
# Single repeatable end-to-end verification script for JARVIS (Phases 0-9).
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

echo "=== [1/5] Shell script syntax check ==="
bash -n "$ROOT_DIR/scripts/termux_start.sh"
bash -n "$ROOT_DIR/scripts/verify_all.sh"
echo "Shell syntax OK"

echo "=== [2/5] Phase 0 Python unit & 110-command router suite ==="
python3 "$ROOT_DIR/tests/run_tests.py"

echo "=== [3/5] CLI --once offline smoke tests ==="
python3 -m jarvis_cli --once "calc 15% of 2400"
python3 -m jarvis_cli --once "10 km ko miles me badlo"
python3 -m jarvis_cli --once "बैटरी कितनी है"
if python3 -m jarvis_cli --once "rm -rf /"; then
  echo "ERROR: malicious command should have exited non-zero!" >&2
  exit 1
fi
echo "CLI smoke tests OK (malicious command blocked as expected)"

echo "=== [4/5] Frontend TypeScript check, Vite production build & DSP/WAV unit check ==="
npm --prefix "$ROOT_DIR/app" run build
node --input-type=module -e '
import assert from "node:assert/strict";
import { computeRms, downsampleTo16kHz, encodeMono16BitWav } from "./app/src/audio/micRecorder.ts";
assert.equal(computeRms(new Float32Array([])), 0);
assert.ok(Math.abs(computeRms(new Float32Array([0.5, -0.5])) - 0.5) < 1e-6);
const d = downsampleTo16kHz(new Float32Array(48000).fill(0.2), 48000);
assert.equal(d.length, 16000);
const w = encodeMono16BitWav(d, 16000);
assert.equal(w.length, 44 + 32000);
assert.equal(new TextDecoder().decode(w.slice(0, 4)), "RIFF");
console.log("micRecorder DSP/WAV tests OK");
'

echo "=== [5/5] Rust backend tests (cargo test) ==="
cargo test --manifest-path "$ROOT_DIR/app/src-tauri/Cargo.toml"

echo "=== ALL CHECKS PASSED ==="
