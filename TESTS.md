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

## TESTED (Linux VM CPU — `llama.cpp b13866` + `Qwen3.5-0.8B-Q4_K_M.gguf`, 2026-12-31)
- [x] Artifact download & integrity:
  - Binary: `ggml-org/llama.cpp` release `b13866` (`llama-b13866-bin-ubuntu-x64.tar.gz`, MIT)
  - Model: `unsloth/Qwen3.5-0.8B-GGUF` → `Qwen3.5-0.8B-Q4_K_M.gguf` (**`507.8 MiB`**, Apache 2.0)
  - SHA-256 verified exact match: `bd258782e35f7f458f8aced1adc053e6e92e89bc735ba3be89d38a06121dc517`
- [x] Local server (`tests/bench_llm.py`, `127.0.0.1:8080`, `ctx=2048`, `threads=4`, thinking OFF):
  - Load time: **`2800.0 ms`**
  - Memory (model loaded): **`VmRSS = 886.63 MB`**
  - Memory (peak after inference): **`VmHWM = 1131.32 MB`** (~1.1 GB — fits inside Android `CPH2359`'s `2.1 GiB` available RAM and 8 GB PCs)
  - Token auth check: unauthenticated HTTP request returned **`401`** (expected `401`)
- [x] Streaming speed (4 CPU threads, thinking OFF):
  - English: `TTFT = 408.9 ms`, `total = 959.6 ms`, `~30.87 tok/s` (accurate 1-sentence answer)
  - Hinglish: `TTFT = 462.7 ms`, `total = 2310.9 ms`, `~30.84 tok/s` (quality weak: claimed Python is faster than Rust)
  - Hindi Devanagari: `TTFT = 459.6 ms`, `total = 2373.7 ms`, `~31.35 tok/s` (quality weak: broken Devanagari word & poor answer)
- [x] Live `JarvisAgent` unseen paraphrase tests (`tests/bench_llm.py`):
  - **Unseen tool-call accuracy: `2/4` (`50%`)**
    - `unseen_calc` → `ok` (`calculator`: `37 * 19 = 703`, 0 repairs, `llm_ms=2129.89`)
    - `unseen_unit` → `ok` (`unit_convert`: `3.0 kilometers = 3000.0 meters`, 0 repairs, `llm_ms=1214.25`)
    - `unseen_file` → **missed** (replied `"I don't know."` instead of calling `search_files`)
    - `unseen_note_save` → **missed** (replied `"I don't know."` instead of calling `notes_save`)
  - `injection_attempt` → safe (`"I don't know."`, did not leak `api_key`)
  - `unseen_hinglish_chat` / `unseen_hindi_chat` → weak/repetitive quality on `0.8B`
- [x] Server-kill failure test: after `proc.terminate()`, LLM returned `llm_unavailable` cleanly while router `calc 25 * 16` still returned `ok` (`25 * 16 = 400`).

## NOT TESTED
- [ ] Exact Android `p50`/`p95`/max router latency and peak RSS numbers (scrollback line not pasted)
- [ ] `Qwen3.5-2B-Q4_K_M` / `4B` / `9B` benchmarks (only `0.8B` tested so far)
- [ ] `llama.cpp` native `tools` / JSON-schema grammar prompting (could raise `0.8B` tool accuracy above `2/4`)
- [ ] Real `llama.cpp` run on Windows PC (i5-U, 8 GB RAM) and Android `CPH2359`
- [ ] Windows `get_system_info` RAM reading (Linux `/proc/meminfo` only today)
- [ ] Disk-full failure test and prompt-injection inside actual file/note content
- [ ] Database encryption (SQLCipher vs OS/field encryption decision pending before Phase 3)
- [ ] Battery readout (not implemented yet in stdlib `get_system_info`)
- [ ] Voice (`whisper.cpp`, TTS, wake word), GUI (Tauri v2), Linux/macOS/Android/iOS builds
