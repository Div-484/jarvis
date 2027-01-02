# Android Companion Guide (Phase 7 — Tested on CPH2359)

## 1. Real Hardware Reality Check (`CPH2359`)
Measured directly on the user's phone (Android 14, `aarch64`, 8 cores, `7.3 GiB` total RAM):
- **Only `~2.1 GiB` RAM is actually free** under normal background load (`2.6 GiB` swap already used).
- Therefore **`tier_0` (`Qwen3.5-0.8B-Q4_K_M`, `507.8 MiB`, ~1.13 GB peak RSS)** is the safe default on Android phones. Running `2B` (`~2.20 GB` peak RSS) risks Android Low Memory Killer (LMK) termination.
- `jarvis_cli/cli.py` now **automatically selects `tier_0`** whenever `/proc/meminfo` reports `< 4.0 GiB` free RAM.

## 2. Installing Termux (Official Source Warning)
Use **F-Droid** or **GitHub Releases** (`termux-app_v0.118.3+github-debug_arm64-v8a.apk`) — **not** Google Play Store (outdated/deprecated build).

## 3. One-Command Restart (After Closing Termux)
No re-download is needed once `llama-cpp` and `~/jarvis/models/Qwen3.5-0.8B-Q4_K_M.gguf` are installed:
```bash
cd ~/jarvis && git pull && bash scripts/termux_start.sh
```
When you type `exit`, `termux_start.sh` automatically stops `llama-server` to save battery and RAM.

## 4. Known Termux Linker Fix
If `llama-server` exits with:
```
cannot locate symbol "_ZNSt6__ndk113__hash_memoryEPKvm"
```
run:
```bash
pkg upgrade -y libc++
```

## 5. Future Native Android `.apk` Roadmap (Tauri v2 Mobile)
- Reuse the same Rust `core/` library (`config`, `router`, `memory` SQLite FTS5, `permissions`, `docs`, `proactive`) compiled via Android NDK (`aarch64-linux-android`).
- Link `llama.cpp` + `whisper.cpp` in-process (or Android foreground service with explicit notification) instead of spawning Termux shells.
- Use Android `TextToSpeech` + `SpeechRecognizer` (offline pack) + WorkManager/AlarmManager for background reminders.
- **Status:** Termux CLI + live offline `Qwen3.5-0.8B-Q4_K_M` = **TESTED on `CPH2359`**. Native `.apk` packaging & signing = **NOT YET BUILT** (requires Android SDK/NDK + release keystore).
