# DECISIONS.md

Record of architectural, product, licensing, and engineering decisions for JARVIS.

## D-001: Public Product, Zero User Data to Creator
- **Status:** Accepted
- **Decision:** Build JARVIS as a free, shareable, local-first personal assistant for any user. Zero telemetry, zero user accounts, zero creator-hosted backend for user data. All user data stays locally on the user's device.
- **Reason:** User requirement — everyone gets their own personal JARVIS and no data comes back to the creator.

## D-002: Distribution Model ("One File per OS" + Separate Model Pack)
- **Status:** Accepted (pending user confirmation on model download UX)
- **Decision:** Ship one small installer per OS (`.exe`, `.dmg`, `.AppImage`/`.deb`, `.apk`; iOS via App Store/TestFlight when ready) and download or import local AI model packs separately with SHA-256 verification.
- **Reason:** A single universal binary cannot run on Windows, macOS, Linux, Android, and iOS. Bundling 1.2–6.6 GB models inside the installer breaks updates, App Store limits, and low-RAM/low-storage usability.

## D-003: Cross-Platform Stack & Zero-Bloat Runtime
- **Status:** Proposed (to verify in Phase 0–1)
- **Decision:**
  - Phase 0: Python CLI prototype strictly for benchmarking LLM accuracy, tool-calling, router latency, and FTS5 behavior (not representative of final idle RAM).
  - Phase 1+: Tauri v2 + Rust core + lightweight web UI, `llama.cpp` sidecar (desktop) / linked library (mobile), `whisper.cpp` (STT), OS-native TTS first, SQLite + FTS5.
- **Reason:** Beats Electron RAM overhead on 8 GB / i5-U machines; avoids requiring Python or Docker for end users.

## D-004: Keep Everything Off C: Drive on User's Dev PC
- **Status:** Accepted
- **Decision:** All JARVIS project files, virtual environments, Rust/Cargo caches, and model files must be stored on the user's ~200 GB secondary drive, NOT `C:\` (only 10–15 GB free).
- **Reason:** Filling `C:\` below a few GB destabilizes Windows and causes failed builds/updates.

## D-005: Scope Pushback — v1 Core Pillars ("Iron Man JARVIS" Reality Check)
- **Status:** Proposed (awaiting user OK)
- **Decision:** Build the "do anything" vision incrementally via a strict Tool Registry + Permission Gate + future MCP plugin system. Proposed v1 pillars:
  1. Fast conversation + exact utilities (calculator, unit converter, timers/reminders)
  2. Voice-first push-to-talk (STT + TTS + interrupt)
  3. Safe OS system control (allowlisted apps, volume, battery/CPU/RAM/disk, screenshot)
  4. Safe local files (search, open, summarize, move/trash with confirmation in allowed folders)
  5. Local memory (editable, exportable, deletable) + user routines
- **Reason:** Trying to ship "everything" at once produces an unreliable demo. Small local models need tight tools, validation, and confirmations.

## D-006: Verified Component Licenses (Ongoing Register)
| Component | License | Verified Source | Redistribution Notes |
|---|---|---|---|
| `ggml-org/llama.cpp` | MIT | GitHub `LICENSE` (checked 2026-12-31) | Preserve copyright & license notice |
| `ggml-org/whisper.cpp` | MIT | GitHub `LICENSE` (checked 2026-12-31) | Preserve copyright & license notice |
| OpenAI Whisper weights | MIT | Public release / guide check (re-verify exact Hugging Face card before bundling) | Preserve license notice |
| `Qwen/Qwen3.5` (0.8B / 2B / 4B / 9B) | Apache 2.0 | Hugging Face `Qwen/Qwen3.5-2B`, `Qwen3.5-4B`, `Qwen3.5-9B` (checked 2026-12-31) | Preserve Apache 2.0 notice + verify derivative GGUF card before distribution |
| SQLite | Public Domain | Pending official page re-check in Phase 0 | N/A |
| SQLCipher (if chosen for DB encryption) | Pending check | NOT YET VERIFIED | Must verify license + cross-platform Windows/mobile build cost before Phase 3 |
| `k2-fsa/sherpa-onnx` | Apache-2.0 (engine) | GitHub API SPDX (checked 2027-01-02) | KWS weight packs must be audited individually before enabling |
| `dscripka/openWakeWord` | Apache-2.0 (code) / **`CC-BY-NC-SA-4.0`** (`hey_jarvis` weights!) | GitHub API + raw `README.md` (checked 2027-01-02) | **Do NOT bundle pre-trained `hey_jarvis` weights** (NonCommercial-ShareAlike training data) |
| `tesseract-ocr/tesseract` & `tessdata_fast` | Apache-2.0 | GitHub API SPDX (checked 2027-01-02) | Approved for opt-in local OCR (`eng` / `hin` packs) |
| `hexgrad/Kokoro-82M` (optional Tier 2/3 TTS) | Apache-2.0 | Hugging Face API card (checked 2027-01-02) | Re-verify every voice pack file before bundling |

## D-007: Open Risks Flagged from Master Prompt v2
- **Tier 1 RAM Target (`< ~3 GB` app + models):** Tight when `qwen3.5:2b` (~2.7 GB download) runs alongside STT. Plan: lazy load/unload STT and LLM separately; measure real peak RAM in Phase 0.
- **SQLite Encryption vs. FTS5:** Standard SQLite has no built-in encryption. SQLCipher adds native build complexity across 5 OSes; column encryption breaks FTS5 search. Decide before Phase 3.
- **Mobile Testing & Real RAM Finding (2026-12-31):** User's Android device is **CPH2359** (Android 14, `aarch64`, 8 cores, `7.3 GiB` total RAM with **`2.1 GiB` available**, `2.6 GiB` swap used, `44 GB` free storage). Even an "8 GB" phone only had ~2.1 GiB free RAM under normal background load — confirming **Tier 0 (`qwen3.5:0.8b` ~1.2 GB)** is the realistic safe target on this phone (`2b` ~2.7 GB risks Android LMK kill / swap thrash). User has no Mac/iPhone yet; macOS/iOS builds require CI and eventually a Mac + Apple Developer account for signing/App Store.
- **Qwen3.5 `llama.cpp` Support (Resolved 2026-12-31):** Verified `ggml-org/llama.cpp` build **`b13866`** runs `unsloth/Qwen3.5-0.8B-GGUF` (`Qwen3.5-0.8B-Q4_K_M.gguf`, `507.8 MiB`, Apache 2.0, SHA-256 `bd258782e35f7f458f8aced1adc053e6e92e89bc735ba3be89d38a06121dc517`) cleanly on CPU.

## D-008: Tier 0 (`0.8B`) Benchmark Verdict (2026-12-31)
- **Measured (Linux VM CPU, 4 threads, ctx `2048`):** `886.6 MB` loaded RSS, `1,131.3 MB` peak RSS, `409–463 ms` TTFT, `~31 tok/s`.
- **Decision:** Keep `Qwen3.5-0.8B-Q4_K_M` **strictly as Tier 0 emergency/ultra-low-RAM fallback** (e.g., Android `CPH2359` with only `2.1 GiB` free RAM).

## D-009: Tier 1 (`2B`) Benchmark Verdict — New Default for 8 GB PCs (2026-12-31)
- **Artifact:** `unsloth/Qwen3.5-2B-GGUF` → `Qwen3.5-2B-Q4_K_M.gguf` (`1,221.5 MiB`, Apache 2.0, SHA-256 `aaf42c8b7c3cab2bf3d69c355048d4a0ee9973d48f16c731c0520ee914699223`).
- **Measured (Linux VM CPU, 4 threads, ctx `4096`):** `1,954.0 MB` loaded RSS, `2,197.6 MB` peak RSS, `630–649 ms` TTFT, `~14.6–15.5 tok/s`, **3/4 exact unseen tool match (4/4 functionally correct)**, clean Hinglish & Hindi Devanagari, safe injection refusal.
- **Decision:** Lock **`Qwen3.5-2B-Q4_K_M`** as **Tier 1 default for 8 GB PCs** (stays under ~3 GB Tier 1 target when STT is lazy-loaded/unloaded separately). Keep `0.8B` for Tier 0 (`< 3–4 GB` free RAM, e.g., Android `CPH2359`).

## D-010: Phase 1 Tauri v2 Implementation Choices (2026-12-31)
- **No TLS in `reqwest`:** `reqwest 0.13.6` configured with `default-features = false, features = ["json"]` because the offline-only LLM client exclusively uses loopback HTTP (`127.0.0.1`). Smaller binary, zero OpenSSL/aws-lc cross-compile pain on Windows/mobile.
- **Bundled SQLite FTS5:** `rusqlite 0.44.0` with `features = ["bundled"]` verified FTS5 `unicode61` works out-of-the-box for English and Hindi Devanagari.
- **Vite 8 default minifier:** Uses built-in Oxc minifier (no deprecated `esbuild` minify option needed).
- **Non-blocking DB lock:** `Mutex<MemoryStore>` is never held across `.await`, keeping `emergency_stop` and `wipe_all_data` responsive and guaranteeing `Send` futures.

## D-011: Phase 2 Voice Architecture & Safety Decisions (2027-01-02)
- **Zero-injection OS-native TTS:** On Windows, PowerShell receives speech text via `$env:JARVIS_TTS_TEXT` (zero script interpolation). macOS uses `say -- <text>`; Linux uses `espeak-ng -- <text>` or `spd-say -- <text>`. Control chars stripped and length capped at 1,000 chars.
- **Window-focused Push-to-Talk first:** `Ctrl+Alt+J` (configurable, requires modifier + key) works while the HUD window is focused. Global OS-wide hotkey plugin (incl. Wayland/X11/macOS accessibility permissions) deferred to Phase 2.1/Phase 6.
- **Wake word OFF by default:** `wake_word_enabled: false` until engine and weight-file licenses (`sherpa-onnx` / `openWakeWord`) are verified individually (see `D-006`).
- **Transcript-before-action STT adapter:** `transcribe_wav()` invokes `whisper-cli` with fixed argv on local `.wav` files (<= 32 MiB) and returns the transcript only; destructive actions remain blocked from voice-only approval (`permissions.rs`).
- **Echo guard & mute:** `begin_listening()` and `transcribe_wav()` refuse input while muted or while OS TTS is speaking (`echo_suppression: true`). `interrupt()`, `emergency_stop`, and `RunEvent::Exit` kill any active TTS child process.

## D-012: Phase 2.1 Mic Capture, Ephemeral WAV Guard & Verified STT Metadata (2027-01-02)
- **Web Audio capture instead of native `cpal`:** Uses `navigator.mediaDevices.getUserMedia` + `AudioContext` + `ScriptProcessorNode` downsampled to 16 kHz mono 16-bit PCM WAV (`app/src/audio/micRecorder.ts`), avoiding fragile native ALSA/CoreAudio/WASAPI C dependencies across desktop CI targets.
- **Zero lingering voice audio on disk:** Recorded WAV bytes are sent over Tauri IPC (`transcribe_audio_bytes`), validated (`validate_wav_bytes`), written to `<data_dir>/tmp/` with Unix `0600` permissions via `TempWavGuard`, and deleted automatically on `Drop` (even on error or panic).
- **Verified `whisper.cpp` catalog:** Added MIT-licensed `ggerganov/whisper.cpp` LFS SHA-256 hashes and exact sizes (`ggml-tiny.bin`, `ggml-base.bin`, `ggml-small.bin`, `ggml-large-v3-turbo-q5_0.bin`) plus `ggml-org/whisper.cpp` release tag `b5907` to `config/models.json`. Binaries/models were **not** downloaded automatically without user approval.
- **Hinglish STT mapping:** `validate_stt_language` maps `"hinglish"` / `"en-hi"` to Whisper `"auto"` mode, while allowing explicit `"en"` or `"hi"`.

## D-013: Phase 3 Storage (Option A) & Productivity Architecture (2027-01-02)
- **Database Encryption Decision (Resolves `D-007`):** Accepted **Option A** — standard bundled SQLite + FTS5 (`unicode61`) + strict secret-blocking (`check_secret()` on all text/tags/titles/descriptions/`.ics`/JSON imports) + OS-level disk encryption (BitLocker / FileVault / Android FBE). Zero cross-compile pain across 5 OSes and instant English/Hindi search remains intact.
- **Local-only Calendar (`.ics` RFC 5545):** Stores events locally with unique `uid`, CRLF export, line unfolding, backslash/comma/semicolon/newline escaping/unescaping, 2 MiB import cap, and idempotent upsert by `uid`.
- **Editable/Exportable/Deletable Memory:** Full JSON export/import (`schema_version: 1`, 5 MiB cap, idempotent `INSERT OR IGNORE`, secret-checked). `wipe_all()` clears every table + FTS5 + `VACUUM`.
- **Allowlisted Routines Only:** Routines can only execute `system_info`, `list_todos`, `list_reminders`, and `list_calendar` — never arbitrary shell commands.

## D-014: Phase 4 Sandboxed Documents & Anti-Injection Q&A (2027-01-02)
- **Pure-Rust PDF extraction (`lopdf 0.48.0`, MIT):** Configured with `default-features = false` (no `rayon`/`image`/`chrono-clock`, zero C deps). Handles page-by-page extraction with `page N` citations; scanned/image-only PDFs fail cleanly and point to Phase 5 OCR.
- **Strict Sandbox & Caps:** `resolve_sandboxed_doc()` confines reads to `allowed_search_dirs` (rejects `..`, absolute/drive paths, symlinks). Size caps: 2 MiB text / 10 MiB PDF / 200 chunks per doc.
- **Untrusted-Document Defense:** `scan_injection_flags()` flags directive/override/command patterns inside docs; `format_untrusted_context()` wraps excerpts inside `<untrusted_document source="..." ref="...">` tags and neutralizes closing tag breakouts (`[/untrusted_document]`). Local LLM lock is released strictly before `.await`.
- **Offline Fallback:** When local LLM is stopped, `ask_documents` still returns cited extractive FTS5 excerpts (`[file · lines/page]`).

## D-015: Phase 5 Wake-Word License Block, Proactive Guardrails & Opt-In OCR (2027-01-02)
- **Wake word kept OFF:** Live audit confirmed `dscripka/openWakeWord` pre-trained `hey_jarvis` weights are **`CC-BY-NC-SA-4.0`** (NonCommercial-ShareAlike), so they MUST NOT be bundled in JARVIS. `k2-fsa/sherpa-onnx` engine is `Apache-2.0`, awaiting an individually audited permissive KWS weight pack.
- **Anti-spam Proactive Engine:** Strictly local signals (`reminder`, `low_disk`, `low_ram`, `high` priority `todo`), midnight-wrapping quiet hours (`23:00–07:00`), `max_suggestions: 3`, and `60`-min dismissal cooldown.
- **Opt-in OCR Only:** `allow_screen_capture: false` by default (zero silent background screenshots). Uses Apache-2.0 `tesseract` + `tessdata_fast` (`eng`/`hin`/`eng+hin`) with fixed argv, 20 MiB cap, and prompt-injection scanning on extracted text.

## D-016: Phases 6–9 Cross-Platform Packaging, Mobile Guardrails & Release Policy (2027-01-02)
- **Phase 6 (Desktop CI):** Expanded GitHub Actions matrix to build Windows NSIS `.exe`, Linux `.deb`, and **macOS `.dmg`** (`macos-latest`, `minimumSystemVersion: 12.0`, valid `icon.icns`). All current CI builds are **unsigned** until release certificates are configured.
- **Phase 7 (Android Termux):** `jarvis_cli/cli.py` now reads `/proc/meminfo` `MemAvailable` and drops automatically to `tier_0` below `4.0 GiB` free RAM (matching `CPH2359`'s `2.1 GiB`). Added `scripts/termux_start.sh` for one-command restart and clean shutdown.
- **Phase 8 (iOS):** Documented in `docs/IOS.md`; native build requires Mac + Xcode + Apple Developer account (not available in current workspace).
- **Phase 9 (Extensions & Governance):** MCP/plugins stay disabled by default (`docs/MCP_EXTENSIONS.md`), gated behind fail-closed `permissions.rs`. Added `docs/USER_GUIDE.md`, `docs/PRIVACY_SECURITY.md`, `docs/INSTALL.md`, and `scripts/verify_all.sh`.






