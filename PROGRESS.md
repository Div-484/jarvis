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
- **Phase 0 (Gate 0):** Complete — 15/15 tests on Linux VM & Android `CPH2359` (`0.247s`); **live offline `Qwen3.5-0.8B-Q4_K_M` verified running on Android `CPH2359` (`llama-cpp` + `pkg upgrade libc++`)**; `0.8B` (`1.13 GB` peak, `~31 tok/s`) & `2B` (`2.20 GB` peak, `~15 tok/s`, strong Hinglish/Hindi) benchmarked on Linux VM CPU.
- **Phase 1 & 1.5 (CI Green):** Complete — CI runs `52991449982` & `52994325715` built both Windows `.exe` NSIS & Linux `.deb` cleanly; `10/10` Rust tests passed (`0.18s`).

## Next Gate (Phase 2 — Voice)
- User OK to begin **Phase 2 (Voice: push-to-talk `Ctrl+Alt+J`, `whisper.cpp` STT adapter, OS-native TTS, interrupt, mic-missing fallback, Orb `listening`/`speaking` sync)**.
- Real Windows PC test of the `.exe` installer pending PC access (SmartScreen, WebView2, idle RAM `< 150 MB`, live sidecar import/start/stop).
