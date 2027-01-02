# PROGRESS.md

Current phase and checklist for JARVIS development.

## Active Phase: Phase 2.1 — Voice Capture & Ephemeral WAV Pipeline (Built & Unit-Tested on Linux VM)
- **Status:** Phase 2 GitHub Actions CI run `53270071660` (`758fd49`) passed **3/3 jobs** (Python + Windows NSIS `.exe` + Linux `.deb`). Phase 2.1 (`micRecorder.ts` Web Audio 16 kHz PCM WAV capture + RMS VAD + `TempWavGuard` ephemeral cleanup + verified `whisper.cpp` metadata in `config/models.json`) is implemented and passes **15/15 Python tests**, `npm run build` (`1.40s`), pure DSP WAV checks, and **14/14 Rust tests (`0.23s`)**.

## What Changed in Phase 2.1
- `config/models.json`: added live-verified `ggerganov/whisper.cpp` MIT LFS SHA-256 hashes & exact byte sizes (`ggml-tiny.bin`, `ggml-base.bin`, `ggml-small.bin`, `ggml-large-v3-turbo-q5_0.bin`) plus `ggml-org/whisper.cpp` release `b5907`.
- `app/src-tauri/src/core/voice.rs`: added `validate_wav_bytes()`, `validate_stt_language()`, `TempWavGuard` (Unix `0600`, auto-deleted on `Drop`), `q5_0` STT model discovery, `vad_enabled`/`language` tracking on `VoiceManager`, and `transcribe_wav_bytes()`.
- `app/src-tauri/src/lib.rs`: extended `set_voice_settings` with `vad_enabled`/`language`, added `transcribe_audio_bytes` command, and added 2 unit tests (`voice_wav_validation_and_ephemeral_cleanup`, `voice_language_normalization_and_vad_setting`).
- `app/src/audio/micRecorder.ts`: zero-dependency Web Audio mic capture, 16 kHz downsampler, mono 16-bit PCM WAV encoder, RMS energy VAD auto-stop (`1.2s` silence, `30s` max clip cap), immediate mic track release on stop/cancel/unmount.
- `app/src/{types.ts,api.ts,App.tsx}`: wired real `MicRecorder` into PTT / `Ctrl+Alt+J`, live RMS mic level bar, `Esc`/STOP immediate mic cancel, Settings **STT Language** selector (`auto`/`en`/`hi`) and **Silence Auto-Stop (VAD)** toggle.

## What Changed in Phase 2
- `config/app.json` & `app/src-tauri/src/core/config.rs`: added `voice` config block (`push_to_talk_shortcut: "Ctrl+Alt+J"`, `wake_word_enabled: false`, `tts_enabled: true`, `language: "auto"`, `vad_enabled: true`, `echo_suppression: true`, `selected_mic: null`, `show_transcript_before_action: true`).
- `app/src-tauri/src/core/voice.rs`:
  - `VoiceManager` with mute, listening, speaking, echo guard, configurable shortcut validation, and clean `interrupt()` / `Drop` child termination
  - Zero-injection OS-native TTS (`windows-sapi` via `$env:JARVIS_TTS_TEXT`, macOS `say --`, Linux `espeak-ng --` / `spd-say --`)
  - Local `whisper-cli` + STT model discovery and `transcribe_wav()` adapter (`.wav` only, <= 32 MiB, fixed argv, returns transcript for review)
  - Linux ALSA input device listing (`arecord -l`)
- `app/src-tauri/src/lib.rs`: added `voice: Mutex<VoiceManager>` to `AppState`, wired `voice.interrupt()` into `emergency_stop` and `RunEvent::Exit`, added 7 voice Tauri commands + 2 unit tests.
- `app/src/{types.ts,api.ts,App.tsx}`: added typed voice API, Settings **Voice Engine** card, Chat composer **Mute / PTT / TTS / Interrupt** buttons, window-focused shortcut listener, and auto OS-TTS on `status === "ok"`.

## What Changed in Phase 1.5
- `app/src-tauri/src/core/models.rs`: SHA-256 offline disk/USB import/verify/delete + `llama-server` binary discovery.
- `app/src-tauri/src/core/sidecar.rs`: loopback `llama-server` start/stop/safe thread cap/exit cleanup.
- `app/src/App.tsx`: **Models & Hardware** tab with Local AI Engine controls and per-tier GGUF import.
- Interactive mobile UI preview artifact created for Android viewing (`jarvis_mobile_preview.html`).

## Completed Phases
- **Phase 0 (Gate 0):** Complete — 15/15 tests on Linux VM & Android `CPH2359` (`0.247s`); live offline `Qwen3.5-0.8B-Q4_K_M` verified on Android `CPH2359`; `0.8B` & `2B` benchmarked on Linux VM CPU.
- **Phase 1, 1.5 & 2 Core (CI Green):** Complete — CI runs `52991449982`, `52994325715`, `53270071660` all `success` (Python + Windows `.exe` NSIS + Linux `.deb`).
- **Phase 2.1 (Linux VM Verified):** Complete — `15/15` Python + `npm run build` (`1.40s`) + pure DSP WAV checks + `14/14` Rust tests (`0.23s`).

## Next Gate (Phase 3 — Memory & Productivity)
- Decide SQLite encryption vs FTS5 (`D-007`: standard SQLite + OS disk encryption vs SQLCipher cross-compile trade-off) before writing Phase 3 schema.
- Build timers, alarms, reminders, to-dos, enhanced notes, `.ics` calendar export/import, and local user routines.
- Real Windows PC test of the `.exe` installer pending PC access (SmartScreen, WebView2, idle RAM `< 150 MB`, live mic `getUserMedia` + `whisper-cli` transcription, live SAPI TTS audio).


