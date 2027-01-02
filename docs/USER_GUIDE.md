# JARVIS User Guide (English & Hinglish Quick Start)

Welcome! **JARVIS** is your **personal, offline-first, zero-telemetry AI assistant**. Your notes, tasks, documents, and chats stay **only on your device** — nothing is sent to the creator.

---

## 1. The 8 Tabs
| Tab | What it does |
|---|---|
| **Chat** | English, Hinglish, and Hindi commands (`calc 15% of 2400`, `10 km ko miles me badlo`, `system info`, `set timer 5 min`, `search docs roadmap`). Includes **Mute**, **PTT (`Ctrl+Alt+J`)**, **TTS**, and **Interrupt** buttons. |
| **Productivity** | Timers & reminders (live countdown), To-Dos (priority + checkbox), searchable/editable FTS5 Notes, local `.ics` Calendar export/import, allowlisted **Routines**, and full JSON **Memory Backup**. |
| **Documents** | Index `.txt`, `.md`, `.csv`, `.tsv`, `.json`, `.log`, and text-based `.pdf` files from your `workspace/` folder with exact **`lines X-Y`** / **`page N`** citations and prompt-injection warnings. Works even when the local AI engine is stopped (offline extractive excerpts). |
| **Proactive & OCR** | Privacy-safe suggestions (due reminders, low disk/RAM, high-priority tasks) with quiet hours (`23:00–07:00`) and cooldown dismissals. Opt-in **Tesseract OCR** for local images (`eng` / `hin`). Shows live-verified wake-word & TTS license table. |
| **Models & Hardware** | Auto-detects CPU/RAM/disk, recommends the safest tier (`tier_0` on low free RAM), starts/stops local `llama-server`, and imports offline `.gguf` models with **SHA-256 verification**. |
| **Activity Log** | Transparent local JSONL audit log with all secrets/tokens redacted (`[REDACTED]`). |
| **Permissions** | Fail-closed policy view (`read`/`navigate` auto-allow; `write`/`execute`/`sensitive` require approval; `external` disabled) + **One-Click Data Wipe**. |
| **Settings** | Push-to-Talk shortcut, STT language (`auto`/`en`/`hi`), Silence Auto-Stop (VAD), OS-native TTS toggle, mic device picker, local `.wav` STT test, and storage path info. |

## 2. Emergency Stop (`Esc` / **STOP**)
Press **`Esc`** or click the red **STOP** button anytime to immediately cancel active mic recording, interrupt speech playback, clear pending approvals, and stop the local `llama-server` engine.

## 3. Keeping Data Safe (Option A Encryption)
- JARVIS refuses to save obvious passwords, `sk-` API keys, CVVs, or card numbers into notes, tasks, calendar events, or imported backups.
- Turn on your OS full-disk encryption:
  - **Windows:** BitLocker / Device Encryption
  - **macOS:** FileVault
  - **Linux:** LUKS
  - **Android:** File-Based Encryption (enabled by default on Android 14)

## 4. Hinglish Quick Tips
- **Fast-path tools bina AI ke bhi chalte hain:** `calc 25 * 16`, `10 km ko miles me badlo`, `बैटरी कितनी है`, `note likho buy ssd tomorrow`, `notes dhundho ssd`, `10 min ka timer lagao`, `todos dikhao`.
- **Voice safety:** Voice transcript pehle chat input mein aata hai review ke liye — voice se koi destructive action bina screen approval ke nahi chalta.
- **Phone (Termux):** Terminal band karne ke baad sirf yeh chalao: `cd ~/jarvis && git pull && bash scripts/termux_start.sh`.
