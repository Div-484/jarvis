# PROGRESS.md

Current phase and checklist for JARVIS development.

## Active Phase: Phase 2 — Voice Core (Built & Unit-Tested on Linux VM)
- **Status:** Phase 2 core (`voice.rs` + Tauri commands + React HUD Voice controls) is implemented and passes `npm run build` (`1.12s`, zero TS errors) + **12/12 Rust tests (`0.23s`)** on Linux VM. Real mic PCM capture, VAD, live `whisper.cpp` STT transcription, global OS-wide hotkeys, and real audio playback remain pending (Phase 2.1 / real hardware).

## What Changed in Phase 2
- `config/app.json` & `app/src-tauri/src/core/config.rs`: added `voice` config block (`push_to_talk_shortcut: "Ctrl+Alt+J"`, `wake_word_enabled: false`, `tts_enabled: true`, `language: "auto"`, `vad_enabled: true`, `echo_suppression: true`, `selected_mic: null`, `show_transcript_before_action: true`).
- `app/src-tauri/src/core/voice.rs`:
  - `VoiceManager` with mute, listening, speaking, echo guard, configurable shortcut validation, and clean `interrupt()` / `Drop` child termination
  - Zero-injection OS-native TTS (`windows-sapi` via `$env:JARVIS_TTS_TEXT`, macOS `say --`, Linux `espeak-ng --` / `spd-say --`)
  - Local `whisper-cli` + STT model discovery and `transcribe_wav()` adapter (`.wav` only, <= 32 MiB, fixed argv, returns transcript for review)
  - Linux ALSA input device listing (`arecord -l`)
- `app/src-tauri/src/lib.rs`: added `voice: Mutex<VoiceManager>` to `AppState`, wired `voice.interrupt()` into `emergency_stop` and `RunEvent::Exit`, added 7 voice Tauri commands + 2 unit tests.
- `app/src/{types.ts,api.ts,App.tsx}`: added typed voice API, Settings **Voice Engine (Phase 2)** card, Chat composer **Mute / PTT / TTS / Interrupt** buttons, window-focused shortcut listener, and auto OS-TTS on `status === "ok"`.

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
- **Phase 2 Core (Linux VM Verified):** Complete — `npm run build` (`1.12s`) + `12/12` Rust tests (`0.23s`).

## Next Gate (Phase 2.1 or Phase 3)
- User OK to pick next phase:
  - **Phase 2.1 (Voice Capture):** live microphone PCM recording to WAV, VAD, verified `whisper.cpp` binary/model download/import metadata, and global OS-wide hotkey.
  - **Phase 3 (Memory & Productivity):** resolve SQLite encryption vs FTS5 decision (`D-007`), timers/alarms/reminders/to-dos/notes/`.ics` calendar, user routines.
- Real Windows PC test of the `.exe` installer pending PC access (SmartScreen, WebView2, idle RAM `< 150 MB`, live sidecar import/start/stop, real SAPI TTS audio).

