# PROGRESS.md

Current phase and checklist for JARVIS development.

## Active Phase: Phase 0 — Python CLI Prototype (Gate 0 Ready for Sign-Off)
- **Status:** Core Phase 0 prototype passed **15/15 tests** on Linux VM (`0.746s`) & Android `CPH2359` (`0.321s`). Real local LLM benchmarks (`llama.cpp b13866`) completed on Linux VM CPU for both **Tier 0 (`Qwen3.5-0.8B-Q4_K_M`: `1.13 GB` peak RSS, `~31 tok/s`, `2/4` unseen tools)** and **Tier 1 (`Qwen3.5-2B-Q4_K_M`: `2.20 GB` peak RSS, `~15 tok/s`, `3/4` exact / `4/4` functionally right tools, strong Hinglish & Hindi)**. Ready for user OK to start **Phase 1 (Tauri v2 desktop app + GitHub Actions CI)**.

## What Changed in Phase 0
- Added config-driven setup (no hardcoded model names):
  - `config/models.json` (Tier 0–3: `Qwen3.5` 0.8B/2B/4B/9B metadata, licenses, context lengths, thinking toggle, SHA-256 placeholders)
  - `config/app.json` (loopback `127.0.0.1`, timeouts, max steps, repair attempts, sandboxed folders, fail-closed permissions)
- Added stdlib-only Python 3.12 prototype (`jarvis_cli/`):
  - `config.py`, `audit.py` (JSONL + secret redaction), `permissions.py` (6 tiers + voice-approval block on destructive actions), `memory.py` (SQLite + FTS5 `unicode61` + secret guard + corruption check)
  - `tools.py` (exact AST `calculator`, `unit_convert`, `get_system_info`, sandboxed `search_files` with traversal/symlink guards, `notes_save`/`notes_search`)
  - `router.py` (fast-path deterministic router for English, Hindi Devanagari, and Hinglish + pre-LLM safety blocks)
  - `llm_client.py` (loopback OpenAI-compatible HTTP client for `llama.cpp`, bearer token from env, thinking toggle hint)
  - `agent.py` (router → tool | LLM → validated tool call → 1 repair attempt → permission gate → execute → verify)
  - `cli.py` (interactive CLI + `--once` + `--channel` + explicit approval prompt)
- Fixed real bug found by tests: Python `\b` word boundary broke Devanagari matching (`बैटरी कितनी है`) in `router.py`. Separated ASCII `\b` terms from Devanagari terms.
- Added `tests/test_commands.json` (110 EN/HI/Hinglish/ambiguous/malicious/chat commands), `tests/run_tests.py`, and `README.md`.

## Remaining to Pass Gate 0
1. Real Windows PC hardware specs + secondary drive letter (`C:` only has ~10–15 GB free).
2. Approved download & SHA-256 verification of `llama.cpp` + small `Qwen3.5` GGUF model (on secondary drive on PC).
3. Measured real LLM numbers: model-loaded RAM, peak RAM, first-token latency, tokens/sec, and LLM tool-call accuracy on unseen paraphrased prompts.
4. Windows-native RAM reading in `get_system_info` (currently Linux `/proc/meminfo` only).
5. User explicit OK to advance to Phase 1 (Tauri v2 Windows app).

## Future Phases (Locked until Gate 0 Passes)
- Phase 1: Tauri v2 Windows app (`.exe`)
- Phase 2: Voice (push-to-talk, `whisper.cpp`, OS TTS, interrupt)
- Phase 3: Memory, productivity, routines
- Phase 4: Documents and data
- Phase 5: Wake word, proactive help, screen reading
- Phase 6: Linux and macOS
- Phase 7: Android
- Phase 8: iOS
- Phase 9: Optional extensions, hardening, installers, user guide
