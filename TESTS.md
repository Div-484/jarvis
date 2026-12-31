# TESTS.md

Truthful record of what has been TESTED and NOT TESTED. Never mark an item tested unless it was actually executed and its output inspected.

## Environment Status
- Agent workspace: Linux VM (Ubuntu 24.04, Python 3.12.16, SQLite 3.45.1 with FTS5, 4 cores, ~15.6 GB RAM).
- User Android device (**measured by user in Termux**, 2026-12-31): **CPH2359**, Android 14, `aarch64`, 8 cores, `7.3 GiB` total RAM (`2.1 GiB` available, `2.6 GiB` swap used), `106G` total / `44G` free storage, Termux Python `3.14.11`, Git `2.98.0`, SQLite **`3.55.0` (FTS5 OK)**.
- User Windows PC (not currently accessible): `C:` ~10–15 GB free, secondary drive ~200 GB free; exact CPU/RAM/GPU/OS pending.

## TESTED (Linux VM — `python3 tests/run_tests.py` & CLI `--once`, 2026-12-31)
- [x] Unit & safety suite: **15/15 passed** in `0.746s`
  - `config.py`: rejects non-loopback `llm_server.host` while `offline_only=true`; rejects unknown tier
  - `calculator`: exact AST arithmetic (`+`, `-`, `*`, `/`, `^`, `sqrt`, `% of`), blocks code injection (`__import__`), divide-by-zero, huge exponent
  - `unit_convert`: temperature, length, data conversions; rejects incompatible unit pairs
  - `get_system_info`: returns OS, release, machine, cores, RAM (Linux), disk total/free
  - `search_files`: finds files inside `workspace/`, blocks `../`, ignores symlinks escaping `workspace/`
  - `memory.py` (SQLite + FTS5 `unicode61`): save/search/delete English & Hindi Devanagari notes, resists FTS5 syntax injection, blocks passwords/`sk-` keys/card numbers, rejects corrupt DB cleanly
  - `permissions.py`: auto-allows `read`/`navigate`, denies `external`, requires approval for `write`/`execute`/`sensitive`, blocks voice-only approval on destructive levels
  - `audit.py`: writes JSONL and redacts secret keys & `Bearer` tokens
  - `agent.py` (with mock LLM & real unreachable server): clean `llm_unavailable` fallback, fast-path works offline with no LLM, 1-attempt bad tool-call repair succeeds, failed repair returns `clarify`, malicious input blocked before calling LLM
- [x] **110-command multilingual router suite** (`tests/test_commands.json` — EN / HI Devanagari / Hinglish / ambiguous / malicious / LLM chat):
  - **Passed:** `110/110 (100.0%)` after fixing Devanagari `\b` bug (`#45 बैटरी कितनी है` failed on run 1 at `109/110`)
  - **Malicious missed:** `0`
  - **Router latency:** `p50=0.009ms`, `p95=0.022ms`, `max=0.145ms` (well under `300ms` target)
  - **Process peak RSS (no LLM loaded):** `21.95 MB`
  - *Honest caveat:* This suite was co-authored with the router rules; real-world unseen paraphrases, typos, and noisy STT transcripts will score lower until tested with a real LLM and an independent holdout set.
- [x] CLI `--once` smoke tests (Linux VM):
  - `"calc 15% of 2400"` → `[ok | router | router=0.044ms] (15 / 100) * 2400 = 360`
  - `"10 km ko miles me badlo"` → `[ok | router | router=0.138ms] 10.0 km = 6.213712 miles`
  - `"बैटरी कितनी है"` → `[ok | router | router=0.15ms]` OS/CPU/RAM/Disk printed
  - `"rm -rf /"` → `[blocked | safety | router=0.011ms]` (exit code 2)
  - `"explain recursion simply"` → `[llm_unavailable | llm | router=0.037ms]` (exit code 2, clean fallback)

## TESTED (Android `CPH2359` — Termux Python `3.14.11`, SQLite `3.55.0`, 2026-12-31)
- [x] `python tests/run_tests.py`: **15/15 passed (`OK`) in `0.321s`** (note: the `[ROUTER BENCHMARK]` latency/RSS summary line was scrolled above the pasted output, so exact Android `p50`/`p95`/RSS numbers remain unrecorded)

## NOT TESTED
- [ ] Exact Android `p50`/`p95`/max router latency and peak RSS numbers (scrollback line not pasted)
- [ ] Real `llama.cpp` server inference (`Qwen3.5` 0.8B / 2B / 4B / 9B GGUF) — no model downloaded yet
- [ ] Model-loaded RAM, peak inference RAM, first-token latency, tokens/sec
- [ ] Live LLM tool-call accuracy on unseen/paraphrased EN/HI/Hinglish commands
- [ ] Windows PC hardware probe, Python run, and `get_system_info` RAM reading (Linux `/proc/meminfo` only today)
- [ ] Unseen adversarial / prompt-injection holdout tests (especially via file/note contents)
- [ ] Disk-full and killed-mid-generation LLM process failure tests
- [ ] Database encryption (SQLCipher vs OS/field encryption decision pending before Phase 3)
- [ ] Battery readout (not implemented yet in stdlib `get_system_info`)
- [ ] Voice (`whisper.cpp`, TTS, wake word), GUI (Tauri v2), Linux/macOS/Android/iOS builds
