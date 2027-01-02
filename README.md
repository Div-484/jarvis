# JARVIS — Local-First, Offline-First, Zero-Telemetry Personal AI Assistant

Free, shareable, cross-platform personal AI assistant inspired by Iron Man's JARVIS. All chats, notes, tasks, calendar events, documents, and logs stay strictly **on the user's device** — zero telemetry, zero accounts, zero creator backend.

## Status (Phases 0–9 Complete on Linux VM + GitHub Actions CI)
| Phase | Scope | Status |
|---|---|---|
| **0** | Python CLI prototype + `Qwen3.5-0.8B` & `2B` CPU benchmarks | Complete — `15/15` tests (`110/110` router); **live `0.8B` tested on Android `CPH2359`** |
| **1–1.5** | Tauri v2 + React HUD + Offline SHA-256 Model Manager + `llama-server` Sidecar | Complete — Windows `.exe`, Linux `.deb`, CI green |
| **2–2.1** | Voice Core (`voice.rs`, zero-injection OS TTS, `whisper-cli` adapter) + Web Audio `16 kHz` WAV capture, RMS VAD & `TempWavGuard` | Complete — CI green |
| **3** | Productivity (Option A: SQLite+FTS5+OS encryption): timers, to-dos, editable notes, `.ics` calendar, allowlisted routines, JSON backup | Complete — CI green |
| **4** | Sandboxed Documents & Data QA (pure-Rust `lopdf 0.48.0`, FTS5 `lines`/`page` citations, `<untrusted_document>` anti-injection) | Complete |
| **5** | Wake-word license audit (`openWakeWord` `hey_jarvis` blocked: `CC-BY-NC-SA-4.0`), anti-spam Proactive Engine, opt-in Tesseract OCR | Complete |
| **6** | Cross-platform desktop packaging (Windows `.exe`, Linux `.deb`, **macOS `.dmg`** CI) + `icon.icns` | Complete — [docs/INSTALL.md](docs/INSTALL.md) |
| **7** | Android Termux auto-tier guardrail (`< 4 GiB` RAM → `tier_0`) + one-command launcher | Complete — [docs/ANDROID.md](docs/ANDROID.md) |
| **8** | iOS architecture & signing/App Store checklist | Documented (needs Mac + Xcode) — [docs/IOS.md](docs/IOS.md) |
| **9** | Optional MCP contract, User Guide, Privacy & Security audit, `scripts/verify_all.sh` | Complete — [docs/USER_GUIDE.md](docs/USER_GUIDE.md) |

## Quick Verification
```bash
bash scripts/verify_all.sh
```

## Documentation
- [docs/USER_GUIDE.md](docs/USER_GUIDE.md) — English & Hinglish quick start
- [docs/INSTALL.md](docs/INSTALL.md) — Windows, Linux & macOS install/uninstall
- [docs/ANDROID.md](docs/ANDROID.md) — Termux setup & `CPH2359` RAM guide
- [docs/IOS.md](docs/IOS.md) — iOS roadmap & prerequisites
- [docs/PRIVACY_SECURITY.md](docs/PRIVACY_SECURITY.md) — Threat model & release signing checklist
- [docs/MCP_EXTENSIONS.md](docs/MCP_EXTENSIONS.md) — Opt-in extension contract (disabled by default)
- [DECISIONS.md](DECISIONS.md) · [PROGRESS.md](PROGRESS.md) · [TESTS.md](TESTS.md)

*Honest note:* See [TESTS.md](TESTS.md) for the exact split between **TESTED** (Linux VM, GitHub Actions CI, Android `CPH2359` Termux) and **NOT TESTED** (real Windows PC `.exe` runtime, real Mac `.dmg` runtime, real microphone/TTS/OCR hardware, signed releases).
