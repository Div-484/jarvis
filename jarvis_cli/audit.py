"""Append-only JSONL audit logger with secret redaction."""

from __future__ import annotations

import json
import re
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

_SECRET_KEYS = re.compile(r"(token|password|secret|api[_-]?key|card|cvv|pin|ssn)", re.IGNORECASE)
_BEARER_PATTERN = re.compile(r"(Bearer\s+)[A-Za-z0-9._\-+/=]+", re.IGNORECASE)


def _redact(value: Any, key: str = "") -> Any:
    if _SECRET_KEYS.search(key):
        return "[REDACTED]"
    if isinstance(value, dict):
        return {k: _redact(v, str(k)) for k, v in value.items()}
    if isinstance(value, list):
        return [_redact(item) for item in value]
    if isinstance(value, str):
        return _BEARER_PATTERN.sub(r"\1[REDACTED]", value)
    return value


class AuditLogger:
    def __init__(self, log_path: Path) -> None:
        self.log_path = log_path
        self.log_path.parent.mkdir(parents=True, exist_ok=True)

    def log(
        self,
        event: str,
        status: str,
        tool_name: str | None = None,
        permission: str | None = None,
        source: str | None = None,
        details: dict[str, Any] | None = None,
    ) -> None:
        record = {
            "ts": datetime.now(timezone.utc).isoformat(),
            "event": event,
            "status": status,
            "tool_name": tool_name,
            "permission": permission,
            "source": source,
            "details": _redact(details or {}),
        }
        line = json.dumps(record, ensure_ascii=False)
        try:
            with self.log_path.open("a", encoding="utf-8") as fh:
                fh.write(line + "\n")
        except OSError:
            # Never crash core commands solely because audit disk write failed; caller handles disk warnings.
            pass
