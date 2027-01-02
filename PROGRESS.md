# PROGRESS.md

Current phase and checklist for JARVIS development.

## Active Phase: Phases 6–9 Complete — Verified End-to-End on Linux VM (CI Queued for macOS + Linux + Windows)
- **Status:** All planned phases **0 through 9** are implemented in-repo and verified by `scripts/verify_all.sh` (**5/5 stages passed**), live `llama-server` (`Qwen3.5-2B-Q4_K_M`) Hinglish smoke test (`401` unauth block + coherent reply + fast-path `12 km → 7.456454 miles`), and browser preview across **all 8 HUD tabs** (zero JS console errors; `favicon.ico` added to eliminate 404). Phase 4 CI run `53278167637` passed (`success`).

## What Changed in Phases 6–9
- **Phase 6 (Desktop Packaging & CI):**
  - Generated macOS `app/src-tauri/icons/icon.icns` (`ic08` PNG chunk), updated `app/src-tauri/tauri.conf.json` (`minimumSystemVersion: "12.0"`).
  - Expanded `.github/workflows/build.yml` with **`macos-latest`** (`npx tauri build --bundles dmg`, artifact `jarvis-macos-dmg`) alongside Windows NSIS `.exe` and Linux `.deb`.
  - Added `docs/INSTALL.md` (Windows non-`C:\`, SmartScreen, Linux Wayland/X11/TTS/OCR, macOS Gatekeeper, clean uninstall).
- **Phase 7 (Android Termux Companion):**
  - Updated `jarvis_cli/cli.py` to auto-select `tier_0` whenever `/proc/meminfo` `MemAvailable < 4.0 GiB` (fixing `CPH2359` risk from `D-007`).
  - Added `scripts/termux_start.sh` (one-command start, health check, `trap` cleanup, `libc++` hint) and `docs/ANDROID.md`.
- **Phase 8 (iOS Roadmap):** Added `docs/IOS.md` (honest prerequisites: Mac + Xcode + Apple Developer account, Metal/jetsam `tier_0` budget, App Store privacy checklist).
- **Phase 9 (MCP, Docs, Security & Verification):**
  - Added `docs/MCP_EXTENSIONS.md` (opt-in disabled-by-default contract), `docs/USER_GUIDE.md` (EN/Hinglish), `docs/PRIVACY_SECURITY.md` (threat model + signing checklist), updated `README.md`.
  - Added `scripts/verify_all.sh` (shell syntax + Python `15/15` & `110/110` + CLI smoke tests + `npm run build` & `micRecorder` DSP/WAV + `cargo test` `22/22`).
  - Added `app/public/favicon.ico` to eliminate the browser preview `favicon.ico` 404.

## Completed Phases
- **Phase 0–5:** Verified on Linux VM + CI runs `52991449982`, `52994325715`, `53270071660`, `53271822243`, `53273401061`, `53278167637` all `success` (Phase 5 `53278796633` running at push time).
- **Phases 6–9:** Complete on Linux VM — `scripts/verify_all.sh` passed **5/5 stages**, live `llama-server` `2B` test passed, 8-tab browser preview passed.

## Remaining Real-Hardware & Release Items (Cannot Run on Headless Linux VM)
- Real Windows 10/11 PC test of `.exe` installer (SmartScreen, WebView2, idle RAM `< 150 MB`, live mic/SAPI TTS/Tesseract OCR).
- Real macOS `.dmg` launch & Gatekeeper check; real Mac/Xcode needed for iOS build.
- Native signed Android `.apk` (Termux CLI + `0.8B` already tested live on `CPH2359`).
- Code signing certificates & `SHA256SUMS.txt` before public distribution.






