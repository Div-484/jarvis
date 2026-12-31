"""Allow running the Phase 0 CLI via `python -m jarvis_cli`."""

from .cli import main

if __name__ == "__main__":
    raise SystemExit(main())
