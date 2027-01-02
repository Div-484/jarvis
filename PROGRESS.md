# PROGRESS.md

Current phase and checklist for JARVIS development.

## Active Phase: Phase 4 — Documents & Data QA (Built & Unit-Tested on Linux VM)
- **Status:** Phase 3 GitHub Actions CI run `53273401061` (`973f444`) passed (**`success`**). Phase 4 (sandboxed document reader, pure-Rust `lopdf 0.48.0` page-by-page PDF extractor, chunked SQLite FTS5 index with `lines`/`page` citations, prompt-injection defense, and `Documents` tab) is implemented and passes `npm run build` (`906ms`, zero TS errors) + **20/20 Rust tests (`0.53s`)**.

## What Changed in Phase 4
- `app/src-tauri/Cargo.toml` & `Cargo.lock`: added `lopdf = { version = "0.48.0", default-features = false }` (MIT, pure Rust, zero C deps).
- `app/src-tauri/src/core/docs.rs`: sandboxed reader (`.txt`, `.md`, `.csv`, `.tsv`, `.json`, `.log`, `.pdf`), symlink/traversal blocker, size caps (`2 MiB` text / `10 MiB` PDF / `200` chunks), CSV/TSV table summary, line/page chunk citations, `scan_injection_flags()`, and `<untrusted_document>` anti-injection envelope formatter.
- `app/src-tauri/src/core/memory.rs`: added `indexed_docs`, `doc_chunks`, `doc_chunks_fts` (`unicode61`) tables, stale-chunk cleanup on re-index, `search_doc_chunks()`, `delete_indexed_doc()`, and `wipe_all()` clearing.
- `app/src-tauri/src/core/{tools.rs,router.rs,agent.rs}`: added read-only `doc_search` tool + EN/Hinglish/Hindi fast-path routes (`"search docs ..."`, `"docs dhundho ..."`, `"डॉक खोजो ..."`) + cited reply formatter with injection warnings.
- `app/src-tauri/src/lib.rs`: added 7 Phase 4 Tauri commands (`list_workspace_docs`, `list_indexed_docs`, `index_document`, `index_all_documents`, `delete_indexed_doc`, `search_documents`, `ask_documents` with offline extractive fallback) + 3 unit tests.
- `app/src/{types.ts,api.ts,App.tsx}` & `app/src/components/DocumentsTab.tsx`: added **Documents** tab with workspace file discovery, Index/Index All, injection warning badges, and cited Q&A box.

## Completed Phases
- **Phase 0 (Gate 0):** Complete — 15/15 tests on Linux VM & Android `CPH2359`; live offline `Qwen3.5-0.8B-Q4_K_M` verified on Android `CPH2359`; `0.8B` & `2B` benchmarked on Linux VM CPU.
- **Phase 1, 1.5, 2, 2.1 & 3 (CI Green):** Complete — CI runs `52991449982`, `52994325715`, `53270071660`, `53271822243`, `53273401061` all `success` (Python + Windows `.exe` NSIS + Linux `.deb`).
- **Phase 4 (Linux VM Verified):** Complete — `npm run build` (`906ms`) + `20/20` Rust tests (`0.53s`).

## Next Gate (Phase 5 — Wake Word Audit, Proactive Help & OCR-First Screen Reading)
- Verify wake-word engine & weight-file licenses (`sherpa-onnx` / `openWakeWord`) before enabling (`D-006`).
- Add opt-in OCR-first screen reading / scanned-PDF fallback plan, privacy-safe proactive suggestions (quiet hours, dismissals, zero spam), and battery readout if feasible.
- Real Windows PC test of the `.exe` installer pending PC access (SmartScreen, WebView2, idle RAM `< 150 MB`, live mic/STT/TTS, Productivity & Documents UI, real multi-page PDF QA).




