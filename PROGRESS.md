# PROGRESS.md

Current phase and checklist for JARVIS development.

## Active Phase: Phase 1 — Tauri v2 Desktop App (Core Built & Tested on Linux VM; CI & Real Hardware Pending)
- **Status:** Phase 1 Tauri v2 + Rust + React/TS desktop app implemented inside `app/` and `.github/workflows/build.yml` added. Frontend builds in `427ms` (`6.18 kB` CSS, `238.39 kB` JS); Rust backend compiles cleanly and passes **8/8 tests (`0.21s`)**, including all **110/110 multilingual commands** and bundled SQLite FTS5. Pushing to GitHub triggers Windows (`.exe` NSIS) and Linux (`.deb`) cloud builds.

## What Changed in Phase 1
- `app/` — Vite 8 + React 19 + TypeScript strict dark HUD:
  - Lightweight pure-CSS animated `Orb` (`idle`/`listening`/`thinking`/`speaking`, respects `prefers-reduced-motion`, ARIA live status)
  - Big **STOP** button (`Escape` shortcut) cancelling active operations & clearing pending approvals
  - `ApprovalModal` showing exact JSON arguments, permission level, tool name, and source before executing `write`/`execute`/`sensitive`
  - Tabs: Chat, Models & Hardware (auto-recommended tier + SHA-256 + license view), Activity Log (redacted JSONL tail), Permissions (one-click local data wipe), Settings
- `app/src-tauri/` — Tauri v2.13.1 + Rust core (`src/core/`):
  - `config.rs` (reads shared `config/app.json` + `config/models.json`, enforces loopback `127.0.0.1`)
  - `hardware.rs` (`sysinfo 0.40.5` probe; drops to `tier_0` whenever available RAM `< 3.5 GB`)
  - `audit.rs` (JSONL append-only + secret/token redaction + wipe)
  - `permissions.rs` (6-level fail-closed policy; blocks voice-only approval on destructive levels)
  - `memory.rs` (bundled `rusqlite 0.44.0` + FTS5 `unicode61`, secret guard, chat history, one-click wipe)
  - `tools.rs` (recursive-descent exact calculator, unit convert, sysinfo probe, sandboxed search resisting `..` & symlinks, notes save/search)
  - `router.rs` (EN / HI Devanagari / Hinglish fast-path + pre-LLM safety blocks)
  - `llm.rs` (loopback HTTP `llama.cpp` client with per-session bearer token, no TLS needed for `127.0.0.1`)
  - `agent.rs` (async `Send`-safe loop, 1-attempt tool repair, approval queue, cancellation flag)
- `.github/workflows/build.yml` — CI running Phase 0 Python tests, Rust tests, frontend build, Windows NSIS `.exe`, and Linux `.deb`.

## Completed Phases
- **Phase 0 (Gate 0):** Complete — 15/15 tests passed on Linux VM (`0.746s`) & Android `CPH2359` (`0.321s`); real `llama.cpp b13866` benchmarks verified for `Qwen3.5-0.8B` (`1.13 GB` peak, `~31 tok/s`, `2/4` unseen tools) and `Qwen3.5-2B` (`2.20 GB` peak, `~15 tok/s`, `3/4` exact / `4/4` functional tools, strong Hinglish & Hindi).

## Remaining to Pass Gate 1
1. GitHub Actions CI passes on both `windows-latest` (`.exe`) and `ubuntu-24.04` (`.deb`).
2. User downloads & tests the real Windows `.exe` on their PC (secondary drive, real idle RAM `< 150 MB` check, approval modal, STOP button).
3. Sidecar auto-spawn/management for `llama-server` + in-app SHA-256 verified model downloader/importer (deferred cleanly or Phase 1.5 before public beta).
4. User explicit OK to advance to **Phase 2 (Voice: push-to-talk, `whisper.cpp`, OS TTS, interrupt)**.
