# Privacy, Security & Release Signing Checklist

## 1. Zero-Telemetry Guarantee
- No analytics SDKs, no crash reporters, no user accounts, no creator backend.
- `offline_only: true` by default; `config.rs` and `jarvis_cli/config.py` **refuse to start** if `llm_server.host` is not a loopback address (`127.0.0.1` / `localhost` / `::1`).
- Local `llama-server` requires a per-session bearer token (verified returning HTTP `401` when unauthenticated).
- `reqwest` is compiled **without TLS** (`default-features = false, features = ["json"]`) because offline loopback HTTP needs zero outbound HTTPS.

## 2. Threat Model & Defenses Implemented
| Risk | Defense |
|---|---|
| Path traversal / symlink escape | `search_allowed_files`, `resolve_sandboxed_doc`, `delete_installed_model` canonicalize paths and reject `..`, drive prefixes, and escaping symlinks. |
| Command injection (TTS / STT / OCR / Calc) | Zero shell string interpolation: Windows TTS passes `$env:JARVIS_TTS_TEXT`; macOS/Linux use `say --` / `espeak-ng --`; `whisper-cli` & `tesseract` use fixed argv; calculator uses pure recursive-descent / AST parser. |
| Prompt injection in files/docs/OCR | `scan_injection_flags()` tags directive strings; `format_untrusted_context()` wraps excerpts in `<untrusted_document>` tags and neutralizes closing-tag breakouts. |
| Voice-only destructive approval | `permissions.rs` blocks `allow_voice_approval_for_destructive: false`; STT returns transcript for review only. |
| Lingering mic audio on disk | `TempWavGuard` writes ephemeral `.wav` with Unix `0600` permissions and deletes it automatically on `Drop` (even on error/panic). |
| Secrets saved in memory/logs | `check_secret()` blocks passwords, CVVs, `sk-` keys, and card numbers across notes, todos, reminders, `.ics`, and JSON imports; `audit.rs` redacts secrets and `Bearer` tokens. |
| Supply-chain / corrupt models | Streaming SHA-256 verification during import; mismatched files are deleted immediately before rename. |
| Non-commercial wake-word license trap | `openWakeWord` pre-trained `hey_jarvis` weights (`CC-BY-NC-SA-4.0`) are **blocked**; wake word stays `false` by default. |

## 3. Release Signing Checklist (Before Public Distribution)
- [ ] **Windows:** Sign `.exe` installer with an EV/OV Authenticode certificate (or Azure Trusted Signing) to clear SmartScreen warnings.
- [ ] **macOS:** Sign & notarize `.dmg` / `.app` with an Apple Developer ID certificate (`xcrun notarytool`) to clear Gatekeeper warnings.
- [ ] **Android:** Sign release `.apk` / `.aab` with a protected upload keystore (never commit keystore to git).
- [ ] **Checksums:** Publish `SHA256SUMS.txt` alongside every GitHub Release.
- [ ] **License notices:** Include MIT (`llama.cpp`, `whisper.cpp`, `lopdf`) and Apache-2.0 (`Qwen3.5`, `tesseract`, `tessdata_fast`) `THIRD_PARTY_NOTICES.txt`.
