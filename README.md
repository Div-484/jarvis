# JARVIS (Phase 0 Prototype)

Local-first, zero-telemetry personal assistant prototype (stdlib-only Python 3.12).

- **No hardcoded model names:** All model tiers, context sizes, licenses, and hashes live in `config/models.json`.
- **Offline-first:** Enforces loopback-only (`127.0.0.1`) LLM server binding when `offline_only: true`.
- **Zero external pip dependencies:** Runs anywhere Python 3.12+ with SQLite FTS5 is available.

## Quick Run (without LLM server)
```bash
python3 tests/run_tests.py
python3 -m jarvis_cli.cli --once "calc 15% of 2400"
python3 -m jarvis_cli.cli --once "10 km ko miles me badlo"
python3 -m jarvis_cli.cli
```

## Windows PC Important Note
Keep the project folder, caches, `llama.cpp`, and GGUF models on your **200 GB secondary drive** — NOT `C:\` (if `C:` only has 10–15 GB free).

## Docs
- `DECISIONS.md` — architecture, product decisions, license register, open risks
- `PROGRESS.md` — active phase and gate checklist
- `TESTS.md` — strict `TESTED` vs `NOT TESTED` record
