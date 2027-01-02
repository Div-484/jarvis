use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use regex::Regex;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::sync::OnceLock;
use uuid::Uuid;

const MAX_EXPORT_IMPORT_BYTES: usize = 5 * 1024 * 1024; // 5 MiB cap
const MAX_ICS_BYTES: usize = 2 * 1024 * 1024; // 2 MiB cap

pub const ALLOWED_ROUTINE_STEPS: &[&str] = &[
    "system_info",
    "list_todos",
    "list_reminders",
    "list_calendar",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteRecord {
    pub note_id: String,
    pub content: String,
    pub tags: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoRecord {
    pub id: String,
    pub title: String,
    pub priority: String,
    pub due_at: Option<String>,
    pub completed: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReminderRecord {
    pub id: String,
    pub title: String,
    pub kind: String, // "timer" | "alarm" | "reminder"
    pub due_at: String,
    pub duration_seconds: Option<u64>,
    pub status: String, // "active" | "done" | "cancelled"
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarEventRecord {
    pub id: String,
    pub uid: String,
    pub title: String,
    pub start_at: String,
    pub end_at: Option<String>,
    pub location: Option<String>,
    pub description: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutineRecord {
    pub id: String,
    pub name: String,
    pub trigger_phrase: String,
    pub steps: Vec<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryExport {
    pub schema_version: u32,
    pub exported_at: String,
    pub notes: Vec<NoteRecord>,
    pub todos: Vec<TodoRecord>,
    pub reminders: Vec<ReminderRecord>,
    pub calendar_events: Vec<CalendarEventRecord>,
    pub routines: Vec<RoutineRecord>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportSummary {
    pub notes: usize,
    pub todos: usize,
    pub reminders: usize,
    pub calendar_events: usize,
    pub routines: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct IndexedDocRecord {
    pub id: String,
    pub relative_path: String,
    pub file_type: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub chunk_count: usize,
    pub injection_warning: bool,
    pub indexed_at: String,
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

fn short_id() -> String {
    Uuid::new_v4().simple().to_string()[..12].to_string()
}

fn normalize_priority(raw: &str) -> Result<String, String> {
    let p = raw.trim().to_lowercase();
    match p.as_str() {
        "" | "medium" | "med" | "normal" => Ok("medium".into()),
        "low" => Ok("low".into()),
        "high" | "urgent" => Ok("high".into()),
        _ => Err(format!("Unsupported priority '{raw}'. Use low, medium, or high.")),
    }
}

fn normalize_reminder_kind(raw: &str) -> Result<String, String> {
    let k = raw.trim().to_lowercase();
    match k.as_str() {
        "timer" | "alarm" | "reminder" => Ok(k),
        _ => Err(format!("Unsupported reminder kind '{raw}'. Use timer, alarm, or reminder.")),
    }
}

fn normalize_reminder_status(raw: &str) -> Result<String, String> {
    let s = raw.trim().to_lowercase();
    match s.as_str() {
        "active" | "done" | "cancelled" => Ok(s),
        _ => Err(format!("Unsupported reminder status '{raw}'. Use active, done, or cancelled.")),
    }
}

fn validate_routine_steps(steps: &[String]) -> Result<Vec<String>, String> {
    if steps.is_empty() {
        return Err("Routine must include at least one allowlisted step.".into());
    }
    let mut cleaned = Vec::new();
    let mut seen = HashSet::new();
    for s in steps {
        let key = s.trim().to_lowercase();
        if !ALLOWED_ROUTINE_STEPS.contains(&key.as_str()) {
            return Err(format!(
                "Unsupported routine step '{s}'. Allowed: {}.",
                ALLOWED_ROUTINE_STEPS.join(", ")
            ));
        }
        if seen.insert(key.clone()) {
            cleaned.push(key);
        }
    }
    Ok(cleaned)
}

fn ics_escape(raw: &str) -> String {
    raw.replace('\\', "\\\\")
        .replace('\r', "")
        .replace('\n', "\\n")
        .replace(';', "\\;")
        .replace(',', "\\,")
}

fn ics_unescape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') | Some('N') => out.push('\n'),
                Some(';') => out.push(';'),
                Some(',') => out.push(','),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn format_ics_utc(raw: &str) -> String {
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return dt.with_timezone(&Utc).format("%Y%m%dT%H%M%SZ").to_string();
    }
    if let Ok(d) = NaiveDate::parse_from_str(raw, "%Y-%m-%d") {
        return d.format("%Y%m%d").to_string();
    }
    Utc::now().format("%Y%m%dT%H%M%SZ").to_string()
}

fn parse_ics_datetime(raw: &str) -> Result<String, String> {
    let v = raw.trim();
    if let Ok(dt) = DateTime::parse_from_rfc3339(v) {
        return Ok(dt.with_timezone(&Utc).to_rfc3339());
    }
    if let Ok(ndt) = NaiveDateTime::parse_from_str(v, "%Y%m%dT%H%M%SZ") {
        return Ok(ndt.and_utc().to_rfc3339());
    }
    if let Ok(ndt) = NaiveDateTime::parse_from_str(v, "%Y%m%dT%H%M%S") {
        return Ok(ndt.and_utc().to_rfc3339());
    }
    if let Ok(d) = NaiveDate::parse_from_str(v, "%Y%m%d") {
        return Ok(d.and_hms_opt(9, 0, 0).unwrap().and_utc().to_rfc3339());
    }
    if let Ok(d) = NaiveDate::parse_from_str(v, "%Y-%m-%d") {
        return Ok(d.and_hms_opt(9, 0, 0).unwrap().and_utc().to_rfc3339());
    }
    Err(format!("Unsupported iCalendar date/time '{v}'."))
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
             );
             CREATE TABLE IF NOT EXISTS todos (
                 id TEXT PRIMARY KEY,
                 title TEXT NOT NULL,
                 priority TEXT NOT NULL DEFAULT 'medium',
                 due_at TEXT,
                 completed INTEGER NOT NULL DEFAULT 0,
                 created_at TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS reminders (
                 id TEXT PRIMARY KEY,
                 title TEXT NOT NULL,
                 kind TEXT NOT NULL DEFAULT 'reminder',
                 due_at TEXT NOT NULL,
                 duration_seconds INTEGER,
                 status TEXT NOT NULL DEFAULT 'active',
                 created_at TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS calendar_events (
                 id TEXT PRIMARY KEY,
                 uid TEXT NOT NULL UNIQUE,
                 title TEXT NOT NULL,
                 start_at TEXT NOT NULL,
                 end_at TEXT,
                 location TEXT,
                 description TEXT,
                 created_at TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS routines (
                 id TEXT PRIMARY KEY,
                 name TEXT NOT NULL UNIQUE,
                 trigger_phrase TEXT NOT NULL,
                 steps_json TEXT NOT NULL,
                 created_at TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS indexed_docs (
                 id TEXT PRIMARY KEY,
                 relative_path TEXT NOT NULL UNIQUE,
                 file_type TEXT NOT NULL,
                 size_bytes INTEGER NOT NULL,
                 sha256 TEXT NOT NULL,
                 chunk_count INTEGER NOT NULL,
                 injection_warning INTEGER NOT NULL DEFAULT 0,
                 indexed_at TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS doc_chunks (
                 id TEXT PRIMARY KEY,
                 doc_id TEXT NOT NULL,
                 citation_ref TEXT NOT NULL,
                 content TEXT NOT NULL,
                 untrusted_flags TEXT NOT NULL DEFAULT '[]'
             );
             CREATE VIRTUAL TABLE IF NOT EXISTS doc_chunks_fts
                 USING fts5(chunk_id UNINDEXED, doc_id UNINDEXED, relative_path, citation_ref, content, tokenize='unicode61');",
        )
        .map_err(|e| format!("Database corrupt or FTS5 unavailable: {e}"))?;
        Ok(Self { conn })
    }

    // --- Notes ---
    pub fn save_note(&self, content: &str, tags: &str) -> Result<NoteRecord, String> {
        let cleaned = content.trim();
        if cleaned.is_empty() {
            return Err("Note content cannot be empty.".into());
        }
        if cleaned.chars().count() > 4000 {
            return Err("Note exceeds 4000 character limit.".into());
        }
        check_secret(cleaned)?;
        let tags_clean: String = tags.trim().chars().take(200).collect();
        check_secret(&tags_clean)?;

        let note_id = short_id();
        let created_at = Utc::now().to_rfc3339();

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

    pub fn update_note(&self, note_id: &str, content: &str, tags: &str) -> Result<bool, String> {
        let cleaned = content.trim();
        if cleaned.is_empty() {
            return Err("Note content cannot be empty.".into());
        }
        if cleaned.chars().count() > 4000 {
            return Err("Note exceeds 4000 character limit.".into());
        }
        check_secret(cleaned)?;
        let tags_clean: String = tags.trim().chars().take(200).collect();
        check_secret(&tags_clean)?;

        let tx = self.conn.unchecked_transaction().map_err(|e| e.to_string())?;
        let affected = tx
            .execute(
                "UPDATE notes SET content = ?1, tags = ?2 WHERE id = ?3",
                params![cleaned, tags_clean, note_id],
            )
            .map_err(|e| e.to_string())?;
        if affected > 0 {
            tx.execute("DELETE FROM notes_fts WHERE id = ?1", params![note_id])
                .map_err(|e| e.to_string())?;
            tx.execute(
                "INSERT INTO notes_fts (id, content, tags) VALUES (?1, ?2, ?3)",
                params![note_id, cleaned, tags_clean],
            )
            .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(affected > 0)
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

    // --- Todos ---
    pub fn add_todo(&self, title: &str, priority: &str, due_at: Option<&str>) -> Result<TodoRecord, String> {
        let clean = title.trim();
        if clean.is_empty() || clean.chars().count() > 300 {
            return Err("To-do title must be 1..300 characters.".into());
        }
        check_secret(clean)?;
        let prio = normalize_priority(priority)?;
        let due = due_at
            .map(|d| d.trim())
            .filter(|d| !d.is_empty())
            .map(|d| d.chars().take(64).collect::<String>());
        let id = short_id();
        let created_at = Utc::now().to_rfc3339();
        self.conn
            .execute(
                "INSERT INTO todos (id, title, priority, due_at, completed, created_at) VALUES (?1, ?2, ?3, ?4, 0, ?5)",
                params![id, clean, prio, due, created_at],
            )
            .map_err(|e| e.to_string())?;
        Ok(TodoRecord {
            id,
            title: clean.to_string(),
            priority: prio,
            due_at: due,
            completed: false,
            created_at,
        })
    }

    pub fn list_todos(&self, include_done: bool) -> Result<Vec<TodoRecord>, String> {
        let sql = if include_done {
            "SELECT id, title, priority, due_at, completed, created_at FROM todos ORDER BY completed ASC, CASE priority WHEN 'high' THEN 0 WHEN 'medium' THEN 1 ELSE 2 END, created_at DESC LIMIT 200"
        } else {
            "SELECT id, title, priority, due_at, completed, created_at FROM todos WHERE completed = 0 ORDER BY CASE priority WHEN 'high' THEN 0 WHEN 'medium' THEN 1 ELSE 2 END, created_at DESC LIMIT 200"
        };
        let mut stmt = self.conn.prepare(sql).map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(TodoRecord {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    priority: r.get(2)?,
                    due_at: r.get(3)?,
                    completed: r.get::<_, i64>(4)? != 0,
                    created_at: r.get(5)?,
                })
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn set_todo_done(&self, id: &str, completed: bool) -> Result<bool, String> {
        let affected = self
            .conn
            .execute(
                "UPDATE todos SET completed = ?1 WHERE id = ?2",
                params![if completed { 1 } else { 0 }, id],
            )
            .map_err(|e| e.to_string())?;
        Ok(affected > 0)
    }

    pub fn delete_todo(&self, id: &str) -> Result<bool, String> {
        let affected = self
            .conn
            .execute("DELETE FROM todos WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(affected > 0)
    }

    // --- Timers, Alarms & Reminders ---
    pub fn add_reminder(
        &self,
        title: &str,
        kind: &str,
        due_at: &str,
        duration_seconds: Option<u64>,
    ) -> Result<ReminderRecord, String> {
        let clean = title.trim();
        if clean.is_empty() || clean.chars().count() > 300 {
            return Err("Reminder title must be 1..300 characters.".into());
        }
        check_secret(clean)?;
        let kind_norm = normalize_reminder_kind(kind)?;
        let due_norm = parse_ics_datetime(due_at)?;
        let id = short_id();
        let created_at = Utc::now().to_rfc3339();
        self.conn
            .execute(
                "INSERT INTO reminders (id, title, kind, due_at, duration_seconds, status, created_at) VALUES (?1, ?2, ?3, ?4, ?5, 'active', ?6)",
                params![id, clean, kind_norm, due_norm, duration_seconds.map(|v| v as i64), created_at],
            )
            .map_err(|e| e.to_string())?;
        Ok(ReminderRecord {
            id,
            title: clean.to_string(),
            kind: kind_norm,
            due_at: due_norm,
            duration_seconds,
            status: "active".into(),
            created_at,
        })
    }

    pub fn list_reminders(&self, include_done: bool) -> Result<Vec<ReminderRecord>, String> {
        let sql = if include_done {
            "SELECT id, title, kind, due_at, duration_seconds, status, created_at FROM reminders ORDER BY due_at ASC LIMIT 200"
        } else {
            "SELECT id, title, kind, due_at, duration_seconds, status, created_at FROM reminders WHERE status = 'active' ORDER BY due_at ASC LIMIT 200"
        };
        let mut stmt = self.conn.prepare(sql).map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                let dur: Option<i64> = r.get(4)?;
                Ok(ReminderRecord {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    kind: r.get(2)?,
                    due_at: r.get(3)?,
                    duration_seconds: dur.map(|v| v.max(0) as u64),
                    status: r.get(5)?,
                    created_at: r.get(6)?,
                })
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn set_reminder_status(&self, id: &str, status: &str) -> Result<bool, String> {
        let norm = normalize_reminder_status(status)?;
        let affected = self
            .conn
            .execute(
                "UPDATE reminders SET status = ?1 WHERE id = ?2",
                params![norm, id],
            )
            .map_err(|e| e.to_string())?;
        Ok(affected > 0)
    }

    pub fn delete_reminder(&self, id: &str) -> Result<bool, String> {
        let affected = self
            .conn
            .execute("DELETE FROM reminders WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(affected > 0)
    }

    // --- Calendar (.ics RFC 5545 local-only) ---
    pub fn add_calendar_event(
        &self,
        uid_opt: Option<&str>,
        title: &str,
        start_at: &str,
        end_at: Option<&str>,
        location: Option<&str>,
        description: Option<&str>,
    ) -> Result<CalendarEventRecord, String> {
        let clean_title = title.trim();
        if clean_title.is_empty() || clean_title.chars().count() > 300 {
            return Err("Event title must be 1..300 characters.".into());
        }
        check_secret(clean_title)?;
        let start_norm = parse_ics_datetime(start_at)?;
        let end_norm = match end_at.map(|s| s.trim()).filter(|s| !s.is_empty()) {
            Some(e) => Some(parse_ics_datetime(e)?),
            None => None,
        };
        let loc_clean = location
            .map(|s| s.trim().chars().take(300).collect::<String>())
            .filter(|s| !s.is_empty());
        if let Some(l) = &loc_clean {
            check_secret(l)?;
        }
        let desc_clean = description
            .map(|s| s.trim().chars().take(2000).collect::<String>())
            .filter(|s| !s.is_empty());
        if let Some(d) = &desc_clean {
            check_secret(d)?;
        }

        let id = short_id();
        let uid = uid_opt
            .map(|u| u.trim())
            .filter(|u| !u.is_empty())
            .map(|u| u.chars().take(180).collect::<String>())
            .unwrap_or_else(|| format!("{}@jarvis.local", Uuid::new_v4().simple()));
        let created_at = Utc::now().to_rfc3339();

        self.conn
            .execute(
                "INSERT INTO calendar_events (id, uid, title, start_at, end_at, location, description, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(uid) DO UPDATE SET
                   title = excluded.title,
                   start_at = excluded.start_at,
                   end_at = excluded.end_at,
                   location = excluded.location,
                   description = excluded.description",
                params![id, uid, clean_title, start_norm, end_norm, loc_clean, desc_clean, created_at],
            )
            .map_err(|e| e.to_string())?;

        Ok(CalendarEventRecord {
            id,
            uid,
            title: clean_title.to_string(),
            start_at: start_norm,
            end_at: end_norm,
            location: loc_clean,
            description: desc_clean,
            created_at,
        })
    }

    pub fn list_calendar_events(&self, limit: usize) -> Result<Vec<CalendarEventRecord>, String> {
        let lim = limit.clamp(1, 200) as i64;
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, uid, title, start_at, end_at, location, description, created_at
                 FROM calendar_events ORDER BY start_at ASC LIMIT ?1",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![lim], |r| {
                Ok(CalendarEventRecord {
                    id: r.get(0)?,
                    uid: r.get(1)?,
                    title: r.get(2)?,
                    start_at: r.get(3)?,
                    end_at: r.get(4)?,
                    location: r.get(5)?,
                    description: r.get(6)?,
                    created_at: r.get(7)?,
                })
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn delete_calendar_event(&self, id: &str) -> Result<bool, String> {
        let affected = self
            .conn
            .execute("DELETE FROM calendar_events WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(affected > 0)
    }

    pub fn export_calendar_ics(&self) -> Result<String, String> {
        let events = self.list_calendar_events(200)?;
        let mut lines = vec![
            "BEGIN:VCALENDAR".to_string(),
            "VERSION:2.0".to_string(),
            "PRODID:-//JARVIS//Local Personal Assistant//EN".to_string(),
            "CALSCALE:GREGORIAN".to_string(),
        ];
        for ev in events {
            lines.push("BEGIN:VEVENT".into());
            lines.push(format!("UID:{}", ics_escape(&ev.uid)));
            lines.push(format!("DTSTAMP:{}", format_ics_utc(&ev.created_at)));
            lines.push(format!("DTSTART:{}", format_ics_utc(&ev.start_at)));
            if let Some(end) = &ev.end_at {
                lines.push(format!("DTEND:{}", format_ics_utc(end)));
            }
            lines.push(format!("SUMMARY:{}", ics_escape(&ev.title)));
            if let Some(loc) = &ev.location {
                lines.push(format!("LOCATION:{}", ics_escape(loc)));
            }
            if let Some(desc) = &ev.description {
                lines.push(format!("DESCRIPTION:{}", ics_escape(desc)));
            }
            lines.push("END:VEVENT".into());
        }
        lines.push("END:VCALENDAR".into());
        Ok(format!("{}\r\n", lines.join("\r\n")))
    }

    pub fn import_calendar_ics(&self, raw: &str) -> Result<usize, String> {
        if raw.len() > MAX_ICS_BYTES {
            return Err("ICS file exceeds 2 MiB safety limit.".into());
        }
        if !raw.contains("BEGIN:VCALENDAR") || !raw.contains("BEGIN:VEVENT") {
            return Err("Invalid .ics content: missing VCALENDAR or VEVENT block.".into());
        }

        // Unfold RFC 5545 folded lines (CRLF/LF followed by space or tab).
        let normalized = raw.replace("\r\n", "\n").replace('\r', "\n");
        let mut unfolded: Vec<String> = Vec::new();
        for line in normalized.lines() {
            if (line.starts_with(' ') || line.starts_with('\t')) && !unfolded.is_empty() {
                if let Some(last) = unfolded.last_mut() {
                    last.push_str(&line[1..]);
                }
            } else {
                unfolded.push(line.to_string());
            }
        }

        let mut in_event = false;
        let mut uid: Option<String> = None;
        let mut title: Option<String> = None;
        let mut start_at: Option<String> = None;
        let mut end_at: Option<String> = None;
        let mut location: Option<String> = None;
        let mut description: Option<String> = None;
        let mut imported = 0usize;

        for line in unfolded {
            if line == "BEGIN:VEVENT" {
                in_event = true;
                uid = None;
                title = None;
                start_at = None;
                end_at = None;
                location = None;
                description = None;
                continue;
            }
            if line == "END:VEVENT" && in_event {
                in_event = false;
                if let (Some(t), Some(s)) = (title.take(), start_at.take()) {
                    self.add_calendar_event(
                        uid.as_deref(),
                        &t,
                        &s,
                        end_at.as_deref(),
                        location.as_deref(),
                        description.as_deref(),
                    )?;
                    imported += 1;
                }
                continue;
            }
            if !in_event {
                continue;
            }
            if let Some((key_raw, val_raw)) = line.split_once(':') {
                let key = key_raw.split(';').next().unwrap_or("").trim().to_uppercase();
                let val = ics_unescape(val_raw.trim());
                match key.as_str() {
                    "UID" => uid = Some(val),
                    "SUMMARY" => title = Some(val),
                    "DTSTART" => start_at = Some(val),
                    "DTEND" => end_at = Some(val),
                    "LOCATION" => location = Some(val),
                    "DESCRIPTION" => description = Some(val),
                    _ => {}
                }
            }
        }
        Ok(imported)
    }

    // --- Routines (allowlisted safe steps only — never arbitrary shell) ---
    pub fn save_routine(
        &self,
        name: &str,
        trigger_phrase: &str,
        steps: &[String],
    ) -> Result<RoutineRecord, String> {
        let clean_name = name.trim();
        let clean_trigger = trigger_phrase.trim();
        if clean_name.is_empty() || clean_name.chars().count() > 80 {
            return Err("Routine name must be 1..80 characters.".into());
        }
        if clean_trigger.is_empty() || clean_trigger.chars().count() > 120 {
            return Err("Routine trigger phrase must be 1..120 characters.".into());
        }
        check_secret(clean_name)?;
        check_secret(clean_trigger)?;
        let valid_steps = validate_routine_steps(steps)?;
        let steps_json = serde_json::to_string(&valid_steps).map_err(|e| e.to_string())?;
        let id = short_id();
        let created_at = Utc::now().to_rfc3339();

        self.conn
            .execute(
                "INSERT INTO routines (id, name, trigger_phrase, steps_json, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(name) DO UPDATE SET
                   trigger_phrase = excluded.trigger_phrase,
                   steps_json = excluded.steps_json",
                params![id, clean_name, clean_trigger, steps_json, created_at],
            )
            .map_err(|e| e.to_string())?;

        Ok(RoutineRecord {
            id,
            name: clean_name.to_string(),
            trigger_phrase: clean_trigger.to_string(),
            steps: valid_steps,
            created_at,
        })
    }

    pub fn list_routines(&self) -> Result<Vec<RoutineRecord>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, trigger_phrase, steps_json, created_at FROM routines ORDER BY name ASC LIMIT 100")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                let steps_json: String = r.get(3)?;
                let steps: Vec<String> = serde_json::from_str(&steps_json).unwrap_or_default();
                Ok(RoutineRecord {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    trigger_phrase: r.get(2)?,
                    steps,
                    created_at: r.get(4)?,
                })
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn get_routine(&self, id: &str) -> Result<Option<RoutineRecord>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, trigger_phrase, steps_json, created_at FROM routines WHERE id = ?1")
            .map_err(|e| e.to_string())?;
        let mut rows = stmt
            .query_map(params![id], |r| {
                let steps_json: String = r.get(3)?;
                let steps: Vec<String> = serde_json::from_str(&steps_json).unwrap_or_default();
                Ok(RoutineRecord {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    trigger_phrase: r.get(2)?,
                    steps,
                    created_at: r.get(4)?,
                })
            })
            .map_err(|e| e.to_string())?;
        match rows.next() {
            Some(row) => Ok(Some(row.map_err(|e| e.to_string())?)),
            None => Ok(None),
        }
    }

    pub fn delete_routine(&self, id: &str) -> Result<bool, String> {
        let affected = self
            .conn
            .execute("DELETE FROM routines WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(affected > 0)
    }

    // --- Editable, Exportable, Deletable Memory JSON ---
    pub fn export_memory_json(&self) -> Result<String, String> {
        let export = MemoryExport {
            schema_version: 1,
            exported_at: Utc::now().to_rfc3339(),
            notes: self.search_notes("", 50)?,
            todos: self.list_todos(true)?,
            reminders: self.list_reminders(true)?,
            calendar_events: self.list_calendar_events(200)?,
            routines: self.list_routines()?,
        };
        serde_json::to_string_pretty(&export).map_err(|e| e.to_string())
    }

    pub fn import_memory_json(&self, raw: &str) -> Result<ImportSummary, String> {
        if raw.len() > MAX_EXPORT_IMPORT_BYTES {
            return Err("Memory JSON exceeds 5 MiB safety limit.".into());
        }
        let data: MemoryExport =
            serde_json::from_str(raw).map_err(|e| format!("Invalid memory JSON: {e}"))?;
        if data.schema_version != 1 {
            return Err(format!("Unsupported memory export schema_version {}.", data.schema_version));
        }

        let mut summary = ImportSummary {
            notes: 0,
            todos: 0,
            reminders: 0,
            calendar_events: 0,
            routines: 0,
        };
        for n in &data.notes {
            check_secret(&n.content)?;
            check_secret(&n.tags)?;
            let tx = self.conn.unchecked_transaction().map_err(|e| e.to_string())?;
            let ins = tx
                .execute(
                    "INSERT OR IGNORE INTO notes (id, content, tags, created_at) VALUES (?1, ?2, ?3, ?4)",
                    params![n.note_id, n.content.trim(), n.tags.trim(), n.created_at],
                )
                .map_err(|e| e.to_string())?;
            if ins > 0 {
                tx.execute(
                    "INSERT INTO notes_fts (id, content, tags) VALUES (?1, ?2, ?3)",
                    params![n.note_id, n.content.trim(), n.tags.trim()],
                )
                .map_err(|e| e.to_string())?;
                summary.notes += 1;
            }
            tx.commit().map_err(|e| e.to_string())?;
        }
        for t in &data.todos {
            check_secret(&t.title)?;
            let prio = normalize_priority(&t.priority)?;
            let ins = self
                .conn
                .execute(
                    "INSERT OR IGNORE INTO todos (id, title, priority, due_at, completed, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![t.id, t.title.trim(), prio, t.due_at, if t.completed { 1 } else { 0 }, t.created_at],
                )
                .map_err(|e| e.to_string())?;
            summary.todos += ins;
        }
        for r in &data.reminders {
            check_secret(&r.title)?;
            let kind = normalize_reminder_kind(&r.kind)?;
            let status = normalize_reminder_status(&r.status)?;
            let due = parse_ics_datetime(&r.due_at)?;
            let ins = self
                .conn
                .execute(
                    "INSERT OR IGNORE INTO reminders (id, title, kind, due_at, duration_seconds, status, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![r.id, r.title.trim(), kind, due, r.duration_seconds.map(|v| v as i64), status, r.created_at],
                )
                .map_err(|e| e.to_string())?;
            summary.reminders += ins;
        }
        for ev in &data.calendar_events {
            self.add_calendar_event(
                Some(&ev.uid),
                &ev.title,
                &ev.start_at,
                ev.end_at.as_deref(),
                ev.location.as_deref(),
                ev.description.as_deref(),
            )?;
            summary.calendar_events += 1;
        }
        for rt in &data.routines {
            self.save_routine(&rt.name, &rt.trigger_phrase, &rt.steps)?;
            summary.routines += 1;
        }
        Ok(summary)
    }

    // --- Sandboxed Document Index (FTS5 unicode61 + untrusted-content flags) ---
    pub fn upsert_indexed_doc(&self, parsed: &super::docs::ParsedDocument) -> Result<IndexedDocRecord, String> {
        let now = Utc::now().to_rfc3339();
        let existing_id: Option<String> = self
            .conn
            .query_row(
                "SELECT id FROM indexed_docs WHERE relative_path = ?1",
                params![parsed.relative_path],
                |r| r.get(0),
            )
            .ok();
        let doc_id = existing_id.unwrap_or_else(short_id);
        let chunk_count = parsed.chunks.len();

        let tx = self.conn.unchecked_transaction().map_err(|e| e.to_string())?;
        // Remove previous chunks so re-indexing never leaves stale citations.
        tx.execute("DELETE FROM doc_chunks WHERE doc_id = ?1", params![doc_id])
            .map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM doc_chunks_fts WHERE doc_id = ?1", params![doc_id])
            .map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT INTO indexed_docs (id, relative_path, file_type, size_bytes, sha256, chunk_count, injection_warning, indexed_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(relative_path) DO UPDATE SET
               file_type = excluded.file_type,
               size_bytes = excluded.size_bytes,
               sha256 = excluded.sha256,
               chunk_count = excluded.chunk_count,
               injection_warning = excluded.injection_warning,
               indexed_at = excluded.indexed_at",
            params![
                doc_id,
                parsed.relative_path,
                parsed.file_type,
                parsed.size_bytes as i64,
                parsed.sha256,
                chunk_count as i64,
                if parsed.has_injection_warning { 1 } else { 0 },
                now
            ],
        )
        .map_err(|e| e.to_string())?;

        for ch in &parsed.chunks {
            let chunk_id = short_id();
            let flags_json = serde_json::to_string(&ch.untrusted_flags).unwrap_or_else(|_| "[]".into());
            tx.execute(
                "INSERT INTO doc_chunks (id, doc_id, citation_ref, content, untrusted_flags)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![chunk_id, doc_id, ch.citation_ref, ch.content, flags_json],
            )
            .map_err(|e| e.to_string())?;
            tx.execute(
                "INSERT INTO doc_chunks_fts (chunk_id, doc_id, relative_path, citation_ref, content)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![chunk_id, doc_id, parsed.relative_path, ch.citation_ref, ch.content],
            )
            .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())?;

        Ok(IndexedDocRecord {
            id: doc_id,
            relative_path: parsed.relative_path.clone(),
            file_type: parsed.file_type.clone(),
            size_bytes: parsed.size_bytes,
            sha256: parsed.sha256.clone(),
            chunk_count,
            injection_warning: parsed.has_injection_warning,
            indexed_at: now,
        })
    }

    pub fn list_indexed_docs(&self) -> Result<Vec<IndexedDocRecord>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, relative_path, file_type, size_bytes, sha256, chunk_count, injection_warning, indexed_at
                 FROM indexed_docs ORDER BY relative_path ASC LIMIT 200",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(IndexedDocRecord {
                    id: r.get(0)?,
                    relative_path: r.get(1)?,
                    file_type: r.get(2)?,
                    size_bytes: r.get::<_, i64>(3)?.max(0) as u64,
                    sha256: r.get(4)?,
                    chunk_count: r.get::<_, i64>(5)?.max(0) as usize,
                    injection_warning: r.get::<_, i64>(6)? != 0,
                    indexed_at: r.get(7)?,
                })
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn search_doc_chunks(&self, query: &str, limit: usize) -> Result<Vec<super::docs::DocChunkHit>, String> {
        let lim = limit.clamp(1, 20) as i64;
        let fts_q = build_fts_query(query);
        if fts_q.is_empty() {
            return Ok(vec![]);
        }
        let mut stmt = self
            .conn
            .prepare(
                "SELECT c.id, c.doc_id, f.relative_path, c.citation_ref, c.content, c.untrusted_flags
                 FROM doc_chunks_fts f
                 JOIN doc_chunks c ON c.id = f.chunk_id
                 WHERE doc_chunks_fts MATCH ?1
                 ORDER BY bm25(doc_chunks_fts)
                 LIMIT ?2",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![fts_q, lim], |r| {
                let flags_raw: String = r.get(5)?;
                let flags: Vec<String> = serde_json::from_str(&flags_raw).unwrap_or_default();
                Ok(super::docs::DocChunkHit {
                    chunk_id: r.get(0)?,
                    doc_id: r.get(1)?,
                    relative_path: r.get(2)?,
                    citation_ref: r.get(3)?,
                    content: r.get(4)?,
                    untrusted_flags: flags,
                })
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn delete_indexed_doc(&self, doc_id: &str) -> Result<bool, String> {
        let tx = self.conn.unchecked_transaction().map_err(|e| e.to_string())?;
        let affected = tx
            .execute("DELETE FROM indexed_docs WHERE id = ?1", params![doc_id])
            .map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM doc_chunks WHERE doc_id = ?1", params![doc_id])
            .map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM doc_chunks_fts WHERE doc_id = ?1", params![doc_id])
            .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(affected > 0)
    }

    pub fn save_chat(&self, role: &str, content: &str, source: &str) -> Result<(), String> {
        let id = short_id();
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
                 DELETE FROM todos;
                 DELETE FROM reminders;
                 DELETE FROM calendar_events;
                 DELETE FROM routines;
                 DELETE FROM indexed_docs;
                 DELETE FROM doc_chunks;
                 DELETE FROM doc_chunks_fts;
                 VACUUM;",
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

