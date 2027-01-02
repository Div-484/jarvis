# PROGRESS.md

Current phase and checklist for JARVIS development.

## Active Phase: Phase 5 — Wake Word Audit, Proactive Help & Opt-In OCR (Built & Unit-Tested on Linux VM)
- **Status:** Phase 5 is implemented and passes `npm run build` (`594ms`, zero TS errors) + **22/22 Rust tests (`0.69s`)**. Phase 4 CI run `53278167637` (`f15f25b`) was `in_progress` at Phase 5 start.

## What Changed in Phase 5
- **Live License Audit (`D-006` / `D-015`):**
  - `dscripka/openWakeWord`: code Apache-2.0, **pre-trained `hey_jarvis` weights = `CC-BY-NC-SA-4.0` (blocked from bundling)**.
  - `k2-fsa/sherpa-onnx`: Apache-2.0 engine (wake word stays **OFF** until specific KWS weight pack audited).
  - `tesseract-ocr/tesseract` + `tessdata_fast`: **Apache-2.0** (approved for opt-in OCR).
  - `hexgrad/Kokoro-82M`: **Apache-2.0** (optional Tier 2/3 TTS; voice packs to be re-verified before bundling).
- `config/app.json` & `app/src-tauri/src/core/config.rs`: added `proactive` (`quiet_hours_start: 23`, `quiet_hours_end: 7`, `cooldown_minutes: 60`, `max_suggestions: 3`, `low_disk_warn_gb: 15.0`, `low_ram_warn_gb: 2.5`) and `ocr` (`enabled: true`, `default_lang: "eng"`, `allow_screen_capture: false`).
- `app/src-tauri/src/core/proactive.rs`: local anti-spam `ProactiveEngine` (quiet hours wrapping midnight, reminder/disk/RAM/high-priority to-do signals, suggestion cap, cooldown dismissal map).
- `app/src-tauri/src/core/ocr.rs`: opt-in Tesseract OCR adapter (fixed argv, `.png/.jpg/.webp/.bmp/.tif/.tiff` <= 20 MiB, `eng`/`hin`/`eng+hin` allowlist, prompt-injection scan on OCR text, zero silent background screenshots).
- `app/src-tauri/src/lib.rs`: added `proactive: Mutex<ProactiveEngine>` to `AppState`, 6 Phase 5 Tauri commands, and 2 unit tests (`proactive_quiet_hours_cap_and_cooldown_dismissals`, `ocr_lang_validation_missing_binary_and_format_guards`).
- `app/src/{types.ts,api.ts,App.tsx}` & `app/src/components/AssistantTab.tsx`: added **Proactive & OCR** sidebar tab with quiet-hours status, dismiss/reset controls, opt-in OCR reader, and live-verified license table.

## Completed Phases
- **Phase 0 (Gate 0):** Complete — 15/15 tests on Linux VM & Android `CPH2359`; live offline `Qwen3.5-0.8B-Q4_K_M` verified on Android `CPH2359`; `0.8B` & `2B` benchmarked on Linux VM CPU.
- **Phase 1, 1.5, 2, 2.1 & 3 (CI Green):** Complete — CI runs `52991449982`, `52994325715`, `53270071660`, `53271822243`, `53273401061` all `success`.
- **Phase 4 (Linux VM Verified):** Complete — `npm run build` (`906ms`) + `20/20` Rust tests (`0.53s`), CI `53278167637` running/pending final check.
- **Phase 5 (Linux VM Verified):** Complete — `npm run build` (`594ms`) + `22/22` Rust tests (`0.69s`).

## Next Gate (Phase 6 — Cross-Platform Hardening: Linux & macOS Packaging + CI)
- Expand GitHub Actions workflow with macOS build target (`macos-latest`, Apple Silicon `.dmg` / build verification).
- Document Linux/macOS permissions, Wayland/X11 hotkey caveats, OS notification notes, and install/uninstall guides.
- Optional real Windows PC test of the `.exe` installer once PC access is available (SmartScreen, WebView2, idle RAM `< 150 MB`, live mic/STT/TTS, Productivity/Documents/Proactive UI).





