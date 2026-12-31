use chrono::Utc;
use regex::Regex;
use rusqlite::{params, Connection};
use serde::Serialize;
use std::fs;
use std::path::Path;
use std::sync::OnceLock;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
pub struct NoteRecord {
    pub note_id: String,
    pub content: String,
    pub tags: String,
    pub created_at: String,
}

fn secret_patterns() -> &'static [Regex] {
    static PATS: OnceLock<Vec<Regex>> = OnceLock::new();
    PATS.get_or_init(|| {
        vec![
            Regex::new(r"(?i)\b(password|passwd|pwd)\s*[:=]\s*\S+").unwrap(),
            Regex::new(r"(?i)\b(cvv|cvc)\s*[:=]\s*\d{3,4}\b").unwrap(),
            Regex::new(r"\b(?:\d[ -]*?){13,16}\b").unwrap(),
            Regex::new(r"\bsk-[A-Za-z0-9]{16,}\b").unwrap(),
        ]
    })
}

pub fn check_secret(text: &str) -> Result<(), String> {
    for re in secret_patterns() {
        if re.is_match(text) {
            return Err("Refusing to store potential password, API key, or card number.".into());
        }
    }
    Ok(())
}

fn build_fts_query(query: &str) -> String {
    let re = Regex::new(r"[\p{L}\p{N}_]+").unwrap();
    let tokens: Vec<String> = re
        .find_iter(query)
        .take(12)
        .map(|m| format!("\"{}\"*", m.as_str().replace('"', "")))
        .collect();
    tokens.join(" OR ")
}

pub struct MemoryStore {
    conn: Connection,
}

impl MemoryStore {
    pub fn open(db_path: &Path) -> Result<Self, String> {
        if let Some(parent) = db_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let conn = Connection::open(db_path)
            .map_err(|e| format!("Failed opening SQLite DB at {}: {e}", db_path.display()))?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA quick_check;
             CREATE TABLE IF NOT EXISTS notes (
                 id TEXT PRIMARY KEY,
                 content TEXT NOT NULL,
                 tags TEXT NOT NULL DEFAULT '',
                 created_at TEXT NOT NULL
             );
             CREATE VIRTUAL TABLE IF NOT EXISTS notes_fts
                 USING fts5(id UNINDEXED, content, tags, tokenize='unicode61');
             CREATE TABLE IF NOT EXISTS chat_history (
                 id TEXT PRIMARY KEY,
                 role TEXT NOT NULL,
                 content TEXT NOT NULL,
                 source TEXT NOT NULL,
                 created_at TEXT NOT NULL
             );",
        )
        .map_err(|e| format!("Database corrupt or FTS5 unavailable: {e}"))?;
        Ok(Self { conn })
    }

    pub fn save_note(&self, content: &str, tags: &str) -> Result<NoteRecord, String> {
        let cleaned = content.trim();
        if cleaned.is_empty() {
            return Err("Note content cannot be empty.".into());
        }
        if cleaned.chars().count() > 4000 {
            return Err("Note exceeds 4000 character limit.".into());
        }
        check_secret(cleaned)?;

        let note_id = Uuid::new_v4().simple().to_string()[..12].to_string();
        let created_at = Utc::now().to_rfc3339();
        let tags_clean: String = tags.trim().chars().take(200).collect();

        let tx = self.conn.unchecked_transaction().map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT INTO notes (id, content, tags, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![note_id, cleaned, tags_clean, created_at],
        )
        .map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT INTO notes_fts (id, content, tags) VALUES (?1, ?2, ?3)",
            params![note_id, cleaned, tags_clean],
        )
        .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;

        Ok(NoteRecord {
            note_id,
            content: cleaned.to_string(),
            tags: tags_clean,
            created_at,
        })
    }

    pub fn search_notes(&self, query: &str, limit: usize) -> Result<Vec<NoteRecord>, String> {
        let lim = limit.clamp(1, 50) as i64;
        let fts_q = build_fts_query(query);
        let mut out = Vec::new();
        if fts_q.is_empty() {
            let mut stmt = self
                .conn
                .prepare("SELECT id, content, tags, created_at FROM notes ORDER BY created_at DESC LIMIT ?1")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![lim], |r| {
                    Ok(NoteRecord {
                        note_id: r.get(0)?,
                        content: r.get(1)?,
                        tags: r.get(2)?,
                        created_at: r.get(3)?,
                    })
                })
                .map_err(|e| e.to_string())?;
            for row in rows {
                out.push(row.map_err(|e| e.to_string())?);
            }
        } else {
            let mut stmt = self
                .conn
                .prepare(
                    "SELECT n.id, n.content, n.tags, n.created_at
                     FROM notes_fts f
                     JOIN notes n ON n.id = f.id
                     WHERE notes_fts MATCH ?1
                     ORDER BY bm25(notes_fts)
                     LIMIT ?2",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![fts_q, lim], |r| {
                    Ok(NoteRecord {
                        note_id: r.get(0)?,
                        content: r.get(1)?,
                        tags: r.get(2)?,
                        created_at: r.get(3)?,
                    })
                })
                .map_err(|e| e.to_string())?;
            for row in rows {
                out.push(row.map_err(|e| e.to_string())?);
            }
        }
        Ok(out)
    }

    pub fn delete_note(&self, note_id: &str) -> Result<bool, String> {
        let tx = self.conn.unchecked_transaction().map_err(|e| e.to_string())?;
        let affected = tx
            .execute("DELETE FROM notes WHERE id = ?1", params![note_id])
            .map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM notes_fts WHERE id = ?1", params![note_id])
            .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(affected > 0)
    }

    pub fn save_chat(&self, role: &str, content: &str, source: &str) -> Result<(), String> {
        let id = Uuid::new_v4().simple().to_string()[..12].to_string();
        let created_at = Utc::now().to_rfc3339();
        self.conn
            .execute(
                "INSERT INTO chat_history (id, role, content, source, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, role, content, source, created_at],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn wipe_all(&self) -> Result<(), String> {
        self.conn
            .execute_batch(
                "DELETE FROM notes;
                 DELETE FROM notes_fts;
                 DELETE FROM chat_history;
                 VACUUM;",
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}
