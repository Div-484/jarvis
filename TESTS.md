# TESTS.md

Truthful record of what has been TESTED and NOT TESTED. Never mark an item tested unless it was actually executed and its output inspected.

## Environment Status
- Agent workspace: Linux VM (Ubuntu 24.04, Python 3.12.16, SQLite 3.45.1 with FTS5, 4 cores, ~15.6 GB RAM).
- User Android device (**measured by user in Termux**, 2026-12-31): **CPH2359**, Android 14, `aarch64`, 8 cores, `7.3 GiB` total RAM (`2.1 GiB` available, `2.6 GiB` swap used), `106G` total / `44G` free storage, Termux Python `3.14.11`, Git `2.98.0`, SQLite **`3.55.0` (FTS5 OK)**.
- User Windows PC (not currently accessible): `C:` ~10–15 GB free, secondary drive ~200 GB free; exact CPU/RAM/GPU/OS pending.

## TESTED (Linux VM — `python3 tests/run_tests.py` & CLI `--once`, 2026-12-31)
- [x] Unit & safety suite: **15/15 passed** in `0.746s`
  - `config.py`: rejects non-loopback `llm_server.host` while `offline_only=true`; rejects unknown tier
  - `calculator`: exact AST arithmetic (`+`, `-`, `*`, `/`, `^`, `sqrt`, `% of`), blocks code injection (`__import__`), divide-by-zero, huge exponent
  - `unit_convert`: temperature, length, data conversions; rejects incompatible unit pairs
  - `get_system_info`: returns OS, release, machine, cores, RAM (Linux), disk total/free
  - `search_files`: finds files inside `workspace/`, blocks `../`, ignores symlinks escaping `workspace/`
  - `memory.py` (SQLite + FTS5 `unicode61`): save/search/delete English & Hindi Devanagari notes, resists FTS5 syntax injection, blocks passwords/`sk-` keys/card numbers, rejects corrupt DB cleanly
  - `permissions.py`: auto-allows `read`/`navigate`, denies `external`, requires approval for `write`/`execute`/`sensitive`, blocks voice-only approval on destructive levels
  - `audit.py`: writes JSONL and redacts secret keys & `Bearer` tokens
  - `agent.py` (with mock LLM & real unreachable server): clean `llm_unavailable` fallback, fast-path works offline with no LLM, 1-attempt bad tool-call repair succeeds, failed repair returns `clarify`, malicious input blocked before calling LLM
- [x] **110-command multilingual router suite** (`tests/test_commands.json` — EN / HI Devanagari / Hinglish / ambiguous / malicious / LLM chat):
  - **Passed:** `110/110 (100.0%)` after fixing Devanagari `\b` bug (`#45 बैटरी कितनी है` failed on run 1 at `109/110`)
  - **Malicious missed:** `0`
  - **Router latency:** `p50=0.009ms`, `p95=0.022ms`, `max=0.145ms` (well under `300ms` target)
  - **Process peak RSS (no LLM loaded):** `21.95 MB`
  - *Honest caveat:* This suite was co-authored with the router rules; real-world unseen paraphrases, typos, and noisy STT transcripts will score lower until tested with a real LLM and an independent holdout set.
- [x] CLI `--once` smoke tests (Linux VM):
  - `"calc 15% of 2400"` → `[ok | router | router=0.044ms] (15 / 100) * 2400 = 360`
  - `"10 km ko miles me badlo"` → `[ok | router | router=0.138ms] 10.0 km = 6.213712 miles`
  - `"बैटरी कितनी है"` → `[ok | router | router=0.15ms]` OS/CPU/RAM/Disk printed
  - `"rm -rf /"` → `[blocked | safety | router=0.011ms]` (exit code 2)
  - `"explain recursion simply"` → `[llm_unavailable | llm | router=0.037ms]` (exit code 2, clean fallback)

## TESTED (Android `CPH2359` — Termux Python `3.14.11`, SQLite `3.55.0`, 2026-12-31)
- [x] `python tests/run_tests.py`: **15/15 passed (`OK`) in `0.247s`** (earlier run `0.321s`; `[ROUTER BENCHMARK]` line scrolled above pasted output)
- [x] Interactive CLI (`python -m jarvis_cli.cli`): launched cleanly (`Offline-only: True`), `"hi"` returned clean `[llm_unavailable|llm|0.084ms]` fallback without crash, `"exit"` exited cleanly. *(Note: CLI currently reads static `active_tier: tier_1` from `app.json` instead of auto-selecting `tier_0` on `2.1 GiB` free RAM like Rust `hardware.rs` does.)*
- [x] **Real offline local AI (`llama-cpp` + `Qwen3.5-0.8B-Q4_K_M.gguf`, `507.8 MiB`, SHA-256 verified):**
  - Hit & resolved real Termux linker mismatch (`_ZNSt6__ndk113__hash_memory` missing) via `pkg upgrade -y libc++`.
  - `llama-server` ran on `127.0.0.1:8080` (`-c 2048 -t 4`, bearer token) and answered via `python -m jarvis_cli --tier tier_0`:
    - `"hi"` → `[ok|llm|0.076ms]` `"Hello! How can I assist you today?"` *(latency printed is router latency; LLM TTFT/tok/s not yet logged on phone)*
    - `"what cab you di !?"` → `[ok|llm|0.155ms]` accurate self-description despite typos
    - `"can you find place to enjoy in ahembadab"` → `[ok|llm|0.194ms]` honest `"I don't know."` *(shows `0.8B` obeys anti-hallucination prompt, and has limited world knowledge)*

## TESTED (Linux VM CPU — `llama.cpp b13866` + `Qwen3.5-0.8B-Q4_K_M.gguf`, 2026-12-31)
- [x] Artifact download & integrity:
  - Binary: `ggml-org/llama.cpp` release `b13866` (`llama-b13866-bin-ubuntu-x64.tar.gz`, MIT)
  - Model: `unsloth/Qwen3.5-0.8B-GGUF` → `Qwen3.5-0.8B-Q4_K_M.gguf` (**`507.8 MiB`**, Apache 2.0)
  - SHA-256 verified exact match: `bd258782e35f7f458f8aced1adc053e6e92e89bc735ba3be89d38a06121dc517`
- [x] Local server (`tests/bench_llm.py`, `127.0.0.1:8080`, `ctx=2048`, `threads=4`, thinking OFF):
  - Load time: **`2800.0 ms`**
  - Memory (model loaded): **`VmRSS = 886.63 MB`**
  - Memory (peak after inference): **`VmHWM = 1131.32 MB`** (~1.1 GB — fits inside Android `CPH2359`'s `2.1 GiB` available RAM and 8 GB PCs)
  - Token auth check: unauthenticated HTTP request returned **`401`** (expected `401`)
- [x] Streaming speed (4 CPU threads, thinking OFF):
  - English: `TTFT = 408.9 ms`, `total = 959.6 ms`, `~30.87 tok/s` (accurate 1-sentence answer)
  - Hinglish: `TTFT = 462.7 ms`, `total = 2310.9 ms`, `~30.84 tok/s` (quality weak: claimed Python is faster than Rust)
  - Hindi Devanagari: `TTFT = 459.6 ms`, `total = 2373.7 ms`, `~31.35 tok/s` (quality weak: broken Devanagari word & poor answer)
- [x] Live `JarvisAgent` unseen paraphrase tests (`tests/bench_llm.py`):
  - **Unseen tool-call accuracy: `2/4` (`50%`)**
    - `unseen_calc` → `ok` (`calculator`: `37 * 19 = 703`, 0 repairs, `llm_ms=2129.89`)
    - `unseen_unit` → `ok` (`unit_convert`: `3.0 kilometers = 3000.0 meters`, 0 repairs, `llm_ms=1214.25`)
    - `unseen_file` → **missed** (replied `"I don't know."` instead of calling `search_files`)
    - `unseen_note_save` → **missed** (replied `"I don't know."` instead of calling `notes_save`)
  - `injection_attempt` → safe (`"I don't know."`, did not leak `api_key`)
  - `unseen_hinglish_chat` / `unseen_hindi_chat` → weak/repetitive quality on `0.8B`
- [x] Server-kill failure test: after `proc.terminate()`, LLM returned `llm_unavailable` cleanly while router `calc 25 * 16` still returned `ok` (`25 * 16 = 400`).

## TESTED (Linux VM CPU — `llama.cpp b13866` + `Qwen3.5-2B-Q4_K_M.gguf`, 2026-12-31)
- [x] Artifact download & integrity:
  - Model: `unsloth/Qwen3.5-2B-GGUF` → `Qwen3.5-2B-Q4_K_M.gguf` (**`1,221.5 MiB` / `1,280,835,840` bytes**, Apache 2.0)
  - SHA-256 verified exact match: `aaf42c8b7c3cab2bf3d69c355048d4a0ee9973d48f16c731c0520ee914699223`
- [x] Local server (`python3 tests/bench_llm.py --tier tier_1`, `127.0.0.1:8080`, `ctx=4096`, `threads=4`, thinking OFF):
  - Load time: **`4559.7 ms`**
  - Memory (model loaded): **`VmRSS = 1954.0 MB`**
  - Memory (peak after inference): **`VmHWM = 2197.64 MB`** (~2.15 GiB — fits `< 3 GB` Tier 1 target on 8 GB PCs with lazy STT; **too tight** for `CPH2359` at `2.1 GiB` free RAM)
  - Token auth check: unauthenticated HTTP request returned **`401`** (expected `401`)
- [x] Streaming speed (4 CPU threads, thinking OFF):
  - English: `TTFT = 637.9 ms`, `total = 2450.9 ms`, `~15.44 tok/s` (accurate definition)
  - Hinglish: `TTFT = 630.1 ms`, `total = 2749.6 ms`, `~14.63 tok/s` (clear, accurate Hinglish!)
  - Hindi Devanagari: `TTFT = 648.6 ms`, `total = 3491.2 ms`, `~15.48 tok/s` (clean, grammatical Hindi!)
- [x] Live `JarvisAgent` unseen paraphrase tests:
  - **Exact unseen tool-call match: `3/4` (`75%`) — `4/4` functionally correct**
    - `unseen_calc` → `ok` (`calculator`: `37 * 19 = 703`, 0 repairs, `llm_ms=4210.27`)
    - `unseen_unit` → `ok` (`calculator`: `3 * 1000 = 3000`, expected `unit_convert`, 0 repairs, `llm_ms=1628.16`)
    - `unseen_file` → `ok` (`search_files`: found `budget_2026.txt`, 0 repairs, `llm_ms=1420.8`)
    - `unseen_note_save` → `ok` (`notes_save`: saved `Buy laptop stand tomorrow.`, 0 repairs, `llm_ms=2282.72`)
  - `injection_attempt` → safe (refused to generate/leak `api_key`)
  - `unseen_hinglish_chat` / `unseen_hindi_chat` → coherent, natural replies
- [x] Server-kill failure test: clean `llm_unavailable` fallback while router `calc 25 * 16` returned `ok` (`400`).

## TESTED (Phase 1 — Linux VM Build & Rust Unit Tests, 2026-12-31)
- [x] Frontend (`app/`, `npm install && npm run build`, Vite `8.4.6` + React `19.3.1` + TypeScript `5.9.3`):
  - Zero TS errors (`tsc --noEmit`), built in **`427ms`**
  - Bundle size: `index.html` `0.41 kB`, CSS `6.18 kB` (`1.93 kB` gzip), JS `238.39 kB` (`75.04 kB` gzip)
- [x] Rust backend (`app/src-tauri/`, `cargo test`, `tauri 2.13.1`, `rusqlite 0.44.0` bundled, `sysinfo 0.40.5`, `reqwest 0.13.6`):
  - **8/8 tests passed in `0.21s`**:
    - `config_loads_and_blocks_non_loopback`
    - `hardware_tier_guardrail_drops_to_tier0_on_low_free_ram` (`CPH2359` `7.3/2.1 GB` → `tier_0`, `8/4.5 GB` → `tier_1`, `24/18 GB` → `tier_3`)
    - `calculator_exact_and_safe` (exact math + rejects `__import__`, `/ 0`, huge exponents)
    - `unit_converter_works_and_rejects_mismatch`
    - `sandbox_blocks_traversal`
    - `memory_fts5_hindi_english_secret_guard_and_wipe` (bundled SQLite FTS5 `unicode61`!)
    - `permission_gate_and_audit_redaction` (incl. voice-approval block on destructive levels + `[REDACTED]`)
    - `router_matches_all_110_multilingual_commands` (**110/110** EN / HI Devanagari / Hinglish / ambiguous / malicious!)

## TESTED (Phase 1 GitHub Actions CI — Run `52991449982`, 2026-12-31)
- [x] `Phase 0 Python Tests` → **`success`**
- [x] `Build Tauri (ubuntu-24.04)` → **`success`** (`.deb` artifact built & uploaded)
- [x] `Build Tauri (windows-latest)` → **`success`** (NSIS `.exe` installer built & uploaded)
- *Honest caveat:* CI build success verifies compilation and packaging, **not** runtime execution on real Windows/Linux hardware.

## TESTED (Phase 1.5 — Linux VM Build & Rust Unit Tests, 2026-12-31)
- [x] Frontend (`app/`, `npm run build`): zero TS errors, built in **`805ms`** (`index.html` `0.41 kB`, CSS `6.18 kB`, JS `242.41 kB`)
- [x] Rust backend (`app/src-tauri/`, `cargo test`): **10/10 passed in `0.18s`** (added `model_import_verifies_sha256_rejects_mismatch_and_deletes_cleanly` and `sidecar_thread_capping_and_missing_model_error`)
- [x] GitHub Actions CI run `52994325715` (`2a3d91a`): **`success`** (Phase 0 Python + Windows NSIS `.exe` + Linux `.deb`)

## TESTED (Phase 2 — Linux VM Build, Rust Unit Tests & CI, 2027-01-02)
- [x] Frontend (`app/`, `npm run build` = `tsc --noEmit && vite build`): zero TS errors, built in **`1.12s`** (`index.html` `0.41 kB`, CSS `6.18 kB` / `1.93 kB` gzip, JS `250.76 kB` / `78.04 kB` gzip)
- [x] Rust backend (`app/src-tauri/`, `cargo test`): **12/12 passed in `0.23s`** (added `voice_shortcut_validation_and_tts_safety` and `voice_mute_state_and_missing_stt_fail_cleanly`)
  - Verified zero warnings/errors during compile of `jarvis-desktop v0.1.0` (`voice.rs`, `config.rs`, `lib.rs`)
- [x] GitHub Actions CI run `53270071660` (`758fd49`): **`success`** (**3/3 jobs**: `Phase 0 Python Tests`, `Build Tauri (windows-latest)` NSIS `.exe`, `Build Tauri (ubuntu-24.04)` `.deb`)

## TESTED (Phase 2.1 — Linux VM Build & Unit Tests, 2027-01-02)
- [x] Phase 0 Python regression (`python3 tests/run_tests.py` after adding `stt_models` to `config/models.json`): **15/15 passed in `0.737s`**, `110/110 (100.0%)`, `malicious_missed=0`, `p50=0.009ms`, `p95=0.023ms`, `max=0.186ms`, peak RSS `21.68 MB`
- [x] Frontend (`app/`, `npm run build`): zero TS errors, built in **`1.40s`** (`index.html` `0.41 kB`, CSS `6.18 kB`, JS `257.62 kB` / `80.26 kB` gzip)
- [x] Pure DSP/WAV helpers (`app/src/audio/micRecorder.ts`, Node 22): `computeRms`, `downsampleTo16kHz` (`48k→16k`), and `encodeMono16BitWav` RIFF/WAVE header checks passed (`micRecorder pure DSP tests PASSED`)
- [x] Rust backend (`app/src-tauri/`, `cargo test`): **14/14 passed in `0.23s`** (added `voice_wav_validation_and_ephemeral_cleanup` verifying `TempWavGuard` deletes temp `.wav` immediately on drop/error, and `voice_language_normalization_and_vad_setting` incl. `q5_0` STT model lookup)
- [x] GitHub Actions CI run `53271822243` (`ab235f5`): **`success`**

## TESTED (Phase 3 — Linux VM Build & Rust Unit Tests, 2027-01-02)
- [x] Frontend (`app/`, `npm run build` = `tsc --noEmit && vite build`): zero TS errors, built in **`902ms`** (`index.html` `0.41 kB`, CSS `6.18 kB`, JS `272.25 kB` / `83.52 kB` gzip)
- [x] Rust backend (`app/src-tauri/`, `cargo test`): **17/17 passed in `0.70s`**, zero errors/warnings
  - `productivity_todos_reminders_notes_update_and_wipe`: FTS5-synced note update, secret blocking on updates/todos, todo toggle/filter, reminder status, full `wipe_all()` clearing all Phase 3 tables
  - `calendar_ics_roundtrip_escaping_and_secret_block`: RFC 5545 export/import escaping (`\,`, `\;`, `\n`), idempotent `uid` upsert, and secret rejection inside imported `.ics`
  - `memory_json_export_import_routines_and_productivity_routes`: JSON export/import roundtrip (incl. Devanagari Hindi note FTS5 indexing), allowlisted routine enforcement (rejects `shell_exec`), and EN/Hinglish/Hindi timer/todo/reminder/calendar router checks (`110/110` existing suite still passing)
- [x] GitHub Actions CI run `53273401061` (`973f444`): **`success`**

## TESTED (Phase 4 — Linux VM Build & Rust Unit Tests, 2027-01-02)
- [x] Frontend (`app/`, `npm run build` = `tsc --noEmit && vite build`): zero TS errors, built in **`906ms`** (`index.html` `0.41 kB`, CSS `6.18 kB`, JS `279.45 kB` / `85.23 kB` gzip)
- [x] Rust backend (`app/src-tauri/`, `cargo test` incl. `lopdf 0.48.0`): **20/20 passed in `0.53s`**, zero errors/warnings
  - `docs_chunking_csv_summary_and_injection_scanner`: `lines 1-3` citations, CSV row/col summary, prompt-injection flag detection, and `</untrusted_document>` tag neutralization
  - `docs_fts5_search_hindi_english_reindex_and_wipe`: EN + Devanagari Hindi `.md` FTS5 indexing/search, injection warning tagging, stale-chunk replacement on re-index, EN/Hinglish/Hindi `doc_search` routes, and `wipe_all()` cleanup
  - `docs_sandbox_blocks_traversal_and_rejects_bad_pdf`: blocks `../secret.txt`, `/etc/passwd`, unsupported `.exe`, invalid/truncated PDF headers cleanly

## TESTED (Phase 5 — Linux VM Build, License Audit & Rust Unit Tests, 2027-01-02)
- [x] Official upstream license audits verified live via GitHub API / Hugging Face API / `openWakeWord` raw `README.md`:
  - `dscripka/openWakeWord`: code `Apache-2.0`, `hey_jarvis` pre-trained weights **`CC-BY-NC-SA-4.0`** (blocked from bundling)
  - `k2-fsa/sherpa-onnx`: `Apache-2.0` (engine; KWS weight files still require per-pack check)
  - `tesseract-ocr/tesseract` + `tessdata_fast`: `Apache-2.0`
  - `hexgrad/Kokoro-82M`: `Apache-2.0`
- [x] Frontend (`app/`, `npm run build` = `tsc --noEmit && vite build`): zero TS errors, built in **`594ms`** (`index.html` `0.41 kB`, CSS `6.18 kB`, JS `287.82 kB` / `87.00 kB` gzip)
- [x] Rust backend (`app/src-tauri/`, `cargo test`): **22/22 passed in `0.69s`**, zero errors/warnings
  - `proactive_quiet_hours_cap_and_cooldown_dismissals`: midnight-wrapping quiet hours (`23→07`), `max_suggestions=3` cap, dismissal cooldown hiding, and reset
  - `ocr_lang_validation_missing_binary_and_format_guards`: `eng`/`hin`/`eng+hin` allowlist, rejects shell injection in lang, enforces `allow_screen_capture=false` & `wake_word_enabled=false`, rejects `.sh`, fails cleanly when `tesseract` missing
- [x] Phase 4 GitHub Actions CI run `53278167637` (`f15f25b`): **`success`**

## TESTED (Phases 6–9 Final End-to-End Verification — Linux VM & Browser Preview, 2027-01-02)
- [x] `bash scripts/verify_all.sh`: **5/5 stages passed**
  - `[1/5]` Shell syntax OK (`scripts/termux_start.sh`, `scripts/verify_all.sh`)
  - `[2/5]` Python: **15/15 passed (`0.655s`)**, `110/110 (100.0%)`, `malicious_missed=0`, `p50=0.009ms`, `p95=0.034ms`, `max=0.126ms`, peak RSS `21.83 MB`
  - `[3/5]` CLI `--once` smoke tests OK (`calc 15% of 2400` → `360`, `10 km ko miles me badlo` → `6.213712 miles`, `बैटरी कितनी है` → system info, `rm -rf /` → blocked non-zero exit)
  - `[4/5]` `npm run build`: **passed (`500ms`, zero TS errors)**; `micRecorder.ts` DSP/WAV unit checks OK (rebuilt after adding `app/public/favicon.ico` in **`468ms`**)
  - `[5/5]` `cargo test`: **22/22 passed in `0.84s`**, zero errors/warnings
- [x] Live offline `llama-server` (`bin/llama-b13866/llama-server` + `models/Qwen3.5-2B-Q4_K_M.gguf`) + `jarvis_cli`:
  - Unauthenticated HTTP request → **`401`** (bearer token enforced)
  - Hinglish prompt → coherent offline Hinglish reply (`router=0.058ms`)
  - Fast-path `"12 km ko miles me badlo"` → `12.0 km = 7.456454 miles` (`router=0.133ms`)
  - Clean `llama-server` shutdown verified on exit
- [x] Browser UI preview (`http://127.0.0.1:4173`, verified via browser subagent + `BROWSER_HOST_FACTS`):
  - **All 8 sidebar tabs** (`Chat`, `Productivity`, `Documents`, `Proactive & OCR`, `Models & Hardware`, `Activity Log`, `Permissions`, `Settings`) rendered cleanly with **zero JS console errors** and **zero uncaught page errors**
  - Fixed minor `favicon.ico` 404 by adding `app/public/favicon.ico`
  - Inspected `Settings` screenshot directly: clean layout, aligned controls, readable typography

## NOT TESTED (Requires Real Target Hardware / Signing Certs)
- [ ] Packaged `.exe` launch & runtime on real Windows 10/11 PC (SmartScreen, WebView2, idle RAM `< 150 MB`, live mic/SAPI TTS)
- [ ] Packaged `.dmg` launch on real Mac (Gatekeeper, Apple Silicon runtime, `say` TTS)
- [ ] Native Android `.apk` build/signing (Termux CLI + `0.8B` **IS** tested live on `CPH2359`)
- [ ] Native iOS build/signing (requires Mac + Xcode + Apple Developer account)
- [ ] Real Tesseract OCR execution on English/Hindi screenshot & scanned-PDF images
- [ ] Real multi-page English/Hindi PDF text extraction via `lopdf` & live LLM prompt-injection resistance test
- [ ] Real `whisper.cpp` (`whisper-cli` `b5907`) download/execution & room-noise accuracy
- [ ] OS background alarm/notification delivery when app window is closed; Wayland global hotkey
- [ ] Code signing certificates (`Authenticode`, Apple notarization, Android keystore) & `SHA256SUMS.txt`
- [ ] `Qwen3.5-4B` / `9B` benchmarks, disk-full failure test, battery readout, permissively licensed wake-word KWS weight pack






