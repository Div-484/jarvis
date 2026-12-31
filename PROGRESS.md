# PROGRESS.md

Current phase and checklist for JARVIS development.

## Active Phase: Phase 1.5 — Offline Model Manager & Sidecar Manager (Built & Tested on Linux VM)
- **Status:** Phase 1 GitHub Actions CI run `52991449982` passed **3/3 jobs** (`Phase 0 Python Tests`, `Build Tauri (ubuntu-24.04)` `.deb`, `Build Tauri (windows-latest)` NSIS `.exe`). Phase 1.5 (`models.rs` SHA-256 offline disk/USB import/verify/delete + `sidecar.rs` `llama-server` start/stop/safe thread cap/exit cleanup + Models tab UI) is now implemented and passes `npm run build` (`805ms`) + **10/10 Rust tests (`0.18s`)**.

## What Changed in Phase 1.5
- `app/src-tauri/src/core/models.rs`:
  - Lists local model files vs `config/models.json`
  - Computes streaming SHA-256 (`verified` / `mismatch` / `unverified` / `missing`)
  - Offline disk/USB import with free-disk-space check (+128 MiB buffer), streaming SHA-256 check, mismatch rejection (deletes `.part` temp file), atomic rename
  - Safe delete (confined strictly inside `<data_dir>/models/`)
  - `llama-server` binary discovery (`<data_dir>/bin/`, `JARVIS_LLAMA_SERVER_BIN`, `PATH`)
- `app/src-tauri/src/core/sidecar.rs`:
  - Spawns `llama-server` strictly bound to `127.0.0.1` with session bearer token, `--ctx-size`, `--threads` (safe cap reserving 1–2 cores), `--no-webui`
  - Cleanly kills child on `emergency_stop`, `stop_sidecar`, `RunEvent::Exit`, and `Drop`
- `app/src/App.tsx`: upgraded **Models & Hardware** tab with Local AI Engine (`Start Engine`, `Stop`, `Verify SHA-256`) and per-tier offline GGUF import + integrity badge + delete button.
- Interactive mobile UI preview artifact created for Android viewing (`jarvis_mobile_preview.html`).

## Completed Phases
- **Phase 0 (Gate 0):** Complete — 15/15 tests on Linux VM & Android `CPH2359`; `Qwen3.5-0.8B` (`1.13 GB` peak, `~31 tok/s`) & `Qwen3.5-2B` (`2.20 GB` peak, `~15 tok/s`, strong Hinglish/Hindi) verified.
- **Phase 1 (CI Green):** Complete — CI run `52991449982` built both Windows `.exe` NSIS & Linux `.deb` cleanly.

## Next Gate (Before Phase 2 Voice)
- Verify Phase 1.5 CI run green.
- Real Windows PC test of the `.exe` installer (SmartScreen, WebView2, idle RAM `< 150 MB`, live sidecar import/start/stop).
- User OK to begin **Phase 2 (Voice: push-to-talk, `whisper.cpp`, OS-native TTS, interrupt)**.
