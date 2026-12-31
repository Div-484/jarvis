"""SQLite + FTS5 local memory and notes store."""

from __future__ import annotations

import re
import sqlite3
import uuid
from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path

_SECRET_PATTERNS = (
    re.compile(r"\b(password|passwd|pwd)\s*[:=]\s*\S+", re.IGNORECASE),
    re.compile(r"\b(cvv|cvc)\s*[:=]\s*\d{3,4}\b", re.IGNORECASE),
    re.compile(r"\b(?:\d[ -]*?){13,16}\b"),  # rough payment card guard
    re.compile(r"\bsk-[A-Za-z0-9]{16,}\b"),
)


class MemoryError(RuntimeError):
    """Raised when memory storage encounters an error or policy block."""


@dataclass(frozen=True)
class NoteRecord:
    note_id: str
    content: str
    tags: str
    created_at: str


def contains_sensitive_secret(text: str) -> str | None:
    for pattern in _SECRET_PATTERNS:
        if pattern.search(text):
            return "Refusing to store potential password, API key, or card number in memory."
    return None


def _build_fts_query(query: str) -> str:
    # Tokenize safely to prevent FTS5 syntax injection from special characters.
    tokens = re.findall(r"[\w\u0900-\u097F]+", query, flags=re.UNICODE)
    if not tokens:
        return ""
    return " OR ".join(f'"{tok}"*' for tok in tokens[:12])


class MemoryStore:
    def __init__(self, db_path: Path) -> None:
        self.db_path = db_path
        self.db_path.parent.mkdir(parents=True, exist_ok=True)
        self._conn = self._open_and_init()

    def _open_and_init(self) -> sqlite3.Connection:
        try:
            conn = sqlite3.connect(str(self.db_path))
            conn.row_factory = sqlite3.Row
            conn.execute("PRAGMA journal_mode=WAL;")
            conn.execute("PRAGMA quick_check;")
            conn.execute(
                """
                CREATE TABLE IF NOT EXISTS notes (
                    id TEXT PRIMARY KEY,
                    content TEXT NOT NULL,
                    tags TEXT NOT NULL DEFAULT '',
                    created_at TEXT NOT NULL
                );
                """
            )
            conn.execute(
                """
                CREATE VIRTUAL TABLE IF NOT EXISTS notes_fts
                USING fts5(id UNINDEXED, content, tags, tokenize='unicode61');
                """
            )
            conn.commit()
            return conn
        except sqlite3.DatabaseError as exc:
            raise MemoryError(f"Database corrupt or unreadable at {self.db_path}: {exc}") from exc

    def save_note(self, content: str, tags: str = "") -> NoteRecord:
        cleaned = content.strip()
        if not cleaned:
            raise MemoryError("Note content cannot be empty.")
        if len(cleaned) > 4000:
            raise MemoryError("Note exceeds 4000 character limit.")
        secret_err = contains_sensitive_secret(cleaned)
        if secret_err:
            raise MemoryError(secret_err)

        note_id = uuid.uuid4().hex[:12]
        created_at = datetime.now(timezone.utc).isoformat()
        tags_clean = tags.strip()[:200]

        with self._conn:
            self._conn.execute(
                "INSERT INTO notes (id, content, tags, created_at) VALUES (?, ?, ?, ?)",
                (note_id, cleaned, tags_clean, created_at),
            )
            self._conn.execute(
                "INSERT INTO notes_fts (id, content, tags) VALUES (?, ?, ?)",
                (note_id, cleaned, tags_clean),
            )

        return NoteRecord(note_id=note_id, content=cleaned, tags=tags_clean, created_at=created_at)

    def search_notes(self, query: str, limit: int = 10) -> list[NoteRecord]:
        limit = max(1, min(limit, 50))
        fts_q = _build_fts_query(query)
        if not fts_q:
            rows = self._conn.execute(
                "SELECT id, content, tags, created_at FROM notes ORDER BY created_at DESC LIMIT ?",
                (limit,),
            ).fetchall()
        else:
            rows = self._conn.execute(
                """
                SELECT n.id, n.content, n.tags, n.created_at
                FROM notes_fts f
                JOIN notes n ON n.id = f.id
                WHERE notes_fts MATCH ?
                ORDER BY bm25(notes_fts)
                LIMIT ?
                """,
                (fts_q, limit),
            ).fetchall()
        return [
            NoteRecord(
                note_id=str(r["id"]),
                content=str(r["content"]),
                tags=str(r["tags"]),
                created_at=str(r["created_at"]),
            )
            for r in rows
        ]

    def delete_note(self, note_id: str) -> bool:
        with self._conn:
            cur = self._conn.execute("DELETE FROM notes WHERE id = ?", (note_id,))
            self._conn.execute("DELETE FROM notes_fts WHERE id = ?", (note_id,))
        return cur.rowcount > 0

    def close(self) -> None:
        self._conn.close()
