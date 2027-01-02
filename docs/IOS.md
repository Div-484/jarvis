# iOS Companion Roadmap (Phase 8 — Architecture & Reality Check)

## Current Status: **NOT BUILT / NOT TESTED**
iOS apps **cannot** be compiled, signed, or distributed from Linux or Windows. Building JARVIS for iPhone requires:
1. A Mac running macOS + **Xcode** (`aarch64-apple-ios`).
2. An **Apple Developer Program** membership (\$99/year) for TestFlight or App Store distribution (or 7-day free personal sideloading via Xcode).

## Planned Architecture (When Mac Access Is Available)
- Reuse the same Rust core (`app/src-tauri/src/core/`) via **Tauri v2 iOS** (`tauri ios init`).
- Bundle `llama.cpp` as a static library using **Metal** GPU acceleration (no background daemon spawns allowed on iOS).
- Enforce strict iOS jetsam memory limits: default to **`tier_0` (`Qwen3.5-0.8B-Q4_K_M`, ~508 MiB)** — do not ship `2B` on standard 4–6 GB RAM iPhones.
- Use native `AVSpeechSynthesizer` (offline TTS) and `SFSpeechRecognizer` (on-device dictation when available).
- Store SQLite DB inside the app sandbox (`Library/Application Support`) with iOS **Complete Data Protection** (`NSFileProtectionComplete`).

## App Store Privacy Checklist
- Zero analytics / zero tracking (`NSPrivacyTracking: false`).
- `NSMicrophoneUsageDescription` explaining Push-to-Talk stays 100% on-device.
- No arbitrary code execution or downloaded executable binaries (`llama.cpp` compiled statically; only `.gguf` data weights downloaded/imported with user consent).
