# PROGRESS.md

Current phase and checklist for JARVIS development.

## Active Phase: Phase 3 — Memory & Productivity (Built & Unit-Tested on Linux VM)
- **Status:** Phase 2.1 GitHub Actions CI run `53271822243` (`ab235f5`) passed (**`success`**). Phase 3 (**Option A**: bundled SQLite + FTS5 + secret-blocking + OS disk encryption) is now implemented and passes `npm run build` (`902ms`, zero TS errors) + **17/17 Rust tests (`0.70s`)**.

## What Changed in Phase 3
- `app/src-tauri/src/core/memory.rs`:
  - Added additive SQLite tables: `todos`, `reminders` (`timer`/`alarm`/`reminder`), `calendar_events` (RFC 5545 `.ics` compatible), and `routines` (allowlisted safe steps only: `system_info`, `list_todos`, `list_reminders`, `list_calendar`)
  - Added `update_note()` (keeps FTS5 synced + runs `check_secret`), `export_calendar_ics()` / `import_calendar_ics()` (CRLF, escaping/unescaping, line unfolding, 2 MiB cap, secret guard), `export_memory_json()` / `import_memory_json()` (5 MiB cap, idempotent)
  - Updated `wipe_all()` to clear all Phase 3 tables + FTS5 + `VACUUM`
- `app/src-tauri/src/core/{tools.rs,router.rs,agent.rs}`: added `timer_set`, `todo_add`, `todo_list`, `reminder_list`, `calendar_list` tools + EN/Hinglish/Hindi fast-path routes (placed after existing routes so 110-command suite stays `110/110`) + formatted replies.
- `app/src-tauri/src/lib.rs`: added 21 Phase 3 Tauri commands (`run_routine`, notes/todos/reminders/calendar/routines CRUD, `.ics` & JSON export/import) + 3 comprehensive unit tests.
- `app/src/{types.ts,api.ts,App.tsx}` & `app/src/components/ProductivityTab.tsx`: added **Productivity** tab with live 1-second timer countdowns, to-dos, searchable/editable FTS5 notes, local `.ics` calendar export/import, allowlisted routines runner, and JSON memory backup/restore.

## Completed Phases
- **Phase 0 (Gate 0):** Complete — 15/15 tests on Linux VM & Android `CPH2359` (`0.247s`); live offline `Qwen3.5-0.8B-Q4_K_M` verified on Android `CPH2359`; `0.8B` & `2B` benchmarked on Linux VM CPU.
- **Phase 1, 1.5, 2 & 2.1 (CI Green):** Complete — CI runs `52991449982`, `52994325715`, `53270071660`, `53271822243` all `success` (Python + Windows `.exe` NSIS + Linux `.deb`).
- **Phase 3 (Linux VM Verified):** Complete — `npm run build` (`902ms`) + `17/17` Rust tests (`0.70s`).

## Next Gate (Phase 4 — Documents & Data QA)
- User OK to start **Phase 4**: sandboxed local document reading/summarization/Q&A (`.txt`, `.md`, `.csv`, `.json`, `.pdf` text extraction evaluation), strict untrusted-document prompt-injection defense, chunked FTS5 indexing, and citation/page references.
- Real Windows PC test of the `.exe` installer pending PC access (SmartScreen, WebView2, idle RAM `< 150 MB`, live mic/STT/TTS, Phase 3 Productivity UI).



