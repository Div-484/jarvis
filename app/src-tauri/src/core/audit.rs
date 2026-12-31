use chrono::Utc;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub ts: String,
    pub event: String,
    pub status: String,
    pub tool_name: Option<String>,
    pub permission: Option<String>,
    pub source: Option<String>,
    pub details: Value,
}

fn secret_key_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)(token|password|secret|api[_-]?key|card|cvv|pin|ssn)").unwrap())
}

fn bearer_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)(Bearer\s+)[A-Za-z0-9._\-+/=]+").unwrap())
}

fn redact_value(val: &Value, key: &str) -> Value {
    if secret_key_re().is_match(key) {
        return Value::String("[REDACTED]".to_string());
    }
    match val {
        Value::Object(map) => {
            let mut out = Map::new();
            for (k, v) in map {
                out.insert(k.clone(), redact_value(v, k));
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.iter().map(|i| redact_value(i, "")).collect()),
        Value::String(s) => Value::String(bearer_re().replace_all(s, "${1}[REDACTED]").to_string()),
        other => other.clone(),
    }
}

#[derive(Debug, Clone)]
pub struct AuditLogger {
    pub path: PathBuf,
}

impl AuditLogger {
    pub fn new(path: PathBuf) -> Self {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        Self { path }
    }

    pub fn log(
        &self,
        event: &str,
        status: &str,
        tool_name: Option<&str>,
        permission: Option<&str>,
        source: Option<&str>,
        details: Value,
    ) {
        let entry = AuditEntry {
            ts: Utc::now().to_rfc3339(),
            event: event.to_string(),
            status: status.to_string(),
            tool_name: tool_name.map(|s| s.to_string()),
            permission: permission.map(|s| s.to_string()),
            source: source.map(|s| s.to_string()),
            details: redact_value(&details, ""),
        };
        if let Ok(line) = serde_json::to_string(&entry) {
            if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&self.path) {
                let _ = writeln!(f, "{line}");
            }
        }
    }

    pub fn recent(&self, limit: usize) -> Vec<AuditEntry> {
        let content = match fs::read_to_string(&self.path) {
            Ok(c) => c,
            Err(_) => return vec![],
        };
        let mut entries: Vec<AuditEntry> = content
            .lines()
            .filter_map(|line| serde_json::from_str::<AuditEntry>(line).ok())
            .collect();
        entries.reverse();
        entries.truncate(limit.clamp(1, 200));
        entries
    }

    pub fn wipe(&self) -> Result<(), String> {
        if self.path.exists() {
            fs::remove_file(&self.path).map_err(|e| format!("Failed wiping audit log: {e}"))?;
        }
        self.log("data_wipe", "ok", None, Some("sensitive"), Some("ui"), json!({"cleared": true}));
        Ok(())
    }
}
