# JARVIS Installation Guide (Windows, Linux, macOS)

JARVIS ships **one small installer per OS** (`jarvis-windows-nsis` `.exe`, `jarvis-linux-deb` `.deb`, `jarvis-macos-dmg` `.dmg`). Local AI model files (`.gguf` and Whisper `.bin`) are kept **separate** and verified with SHA-256 before use.

> **Important (Disk Space):** If your Windows `C:` drive has limited free space (e.g., `10–15 GB`), keep all downloaded `.gguf` models and workspace files on a **secondary drive** (e.g., `D:\JARVIS\models\`).

---

## 1. Windows 10 / 11 (`.exe` NSIS Installer)
- **Requirements:** Windows 10 (1809+) or 11, WebView2 Runtime (preinstalled on Windows 11), minimum `8 GB` RAM / i5-U recommended for `tier_1` (`Qwen3.5-2B-Q4_K_M`, ~1.22 GB).
- **Install:** Download `jarvis-windows-nsis` artifact from GitHub Actions and run the `.exe` (`currentUser` install — no admin required).
- **SmartScreen note:** Because current CI builds are **unsigned**, Windows SmartScreen may show *"Windows protected your PC"*. Click **More info → Run anyway** only if you built it or downloaded it from your own trusted GitHub Actions run.
- **Voice / TTS:** Uses built-in Windows SAPI (`System.Speech` via `$env:JARVIS_TTS_TEXT`, zero shell interpolation). Allow Microphone access in **Settings → Privacy & security → Microphone**.
- **Optional OCR:** Install Tesseract (`Apache-2.0`) and add it to `PATH` or set `JARVIS_TESSERACT_BIN`.
- **Uninstall:** Windows **Settings → Apps → Installed apps → JARVIS → Uninstall**. Optionally delete `%APPDATA%\org.jarvislocal.desktop` to remove all local notes/DB/models.

---

## 2. Linux (`.deb` — Ubuntu 24.04 / Debian)
- **Install:**
  ```bash
  sudo apt install ./JARVIS_*.deb
  ```
- **Optional Voice TTS & OCR packages (all local, offline):**
  ```bash
  sudo apt install -y espeak-ng tesseract-ocr tesseract-ocr-eng tesseract-ocr-hin alsa-utils
  ```
- **Wayland / X11 note:** Push-to-talk shortcut (`Ctrl+Alt+J`) currently works **while the JARVIS window is focused**. Global OS-wide hotkeys on Wayland require XDG Desktop Portal permission and are intentionally deferred.
- **Uninstall:**
  ```bash
  sudo apt remove jarvis
  rm -rf ~/.local/share/org.jarvislocal.desktop
  ```

---

## 3. macOS 12+ Apple Silicon / Intel (`.dmg`)
- **Install:** Open the `.dmg` artifact from GitHub Actions (`jarvis-macos-dmg`) and drag **JARVIS.app** to **Applications**.
- **Gatekeeper note:** Unsigned CI builds show *"cannot be opened because the developer cannot be verified"*. Right-click → **Open** (or **System Settings → Privacy & Security → Open Anyway**) only for your own trusted build. Code signing + notarization require an Apple Developer Program account (see [docs/PRIVACY_SECURITY.md](PRIVACY_SECURITY.md)).
- **Permissions:** Allow **Microphone** when prompted for Push-to-Talk. Built-in macOS `say` provides zero-setup offline TTS.
- **Uninstall:** Drag `JARVIS.app` to Trash and remove `~/Library/Application Support/org.jarvislocal.desktop`.

---

## 4. Placing Local AI Engine & Models (Offline, SHA-256 Verified)
1. **Engine binary:** Place `llama-server` (MIT, `ggml-org/llama.cpp` `b13866` or newer) inside `<app_data_dir>/bin/` (or set `JARVIS_LLAMA_SERVER_BIN`).
2. **LLM model pack:** Copy verified `.gguf` files from USB/disk using **Models & Hardware → Import**. SHA-256 hashes are listed in `config/models.json`:
   - `tier_0` (`< 4 GB` free RAM / Android): `Qwen3.5-0.8B-Q4_K_M.gguf` (`507.8 MiB`)
   - `tier_1` (8 GB PC default): `Qwen3.5-2B-Q4_K_M.gguf` (`1,221.5 MiB`)
3. **Optional STT (`whisper.cpp` `b5907`, MIT):** Place `whisper-cli` in `<app_data_dir>/bin/` and `ggml-tiny.bin` / `ggml-base.bin` in `<app_data_dir>/models/`.
