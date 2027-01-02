use chrono::{DateTime, Timelike, Utc};
use serde::Serialize;
use std::collections::HashMap;

use super::config::ProactiveConfig;
use super::hardware::HardwareInfo;
use super::memory::{ReminderRecord, TodoRecord};

#[derive(Debug, Clone, Serialize)]
pub struct Suggestion {
    pub id: String,
    pub category: String, // "reminder" | "todo" | "system"
    pub severity: String, // "info" | "warn"
    pub title: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProactiveReport {
    pub enabled: bool,
    pub quiet_hours_active: bool,
    pub quiet_hours_window: String,
    pub suggestions: Vec<Suggestion>,
    pub dismissed_count: usize,
}

pub fn is_in_quiet_hours(hour: u32, start: u32, end: u32) -> bool {
    let h = hour % 24;
    let s = start % 24;
    let e = end % 24;
    if s == e {
        return false;
    }
    if s < e {
        h >= s && h < e
    } else {
        // Wraps midnight (e.g. 23 -> 07).
        h >= s || h < e
    }
}

pub struct ProactiveEngine {
    pub enabled: bool,
    dismissed_until: HashMap<String, i64>,
}

impl ProactiveEngine {
    pub fn from_config(cfg: &ProactiveConfig) -> Self {
        Self {
            enabled: cfg.enabled,
            dismissed_until: HashMap::new(),
        }
    }

    pub fn dismiss(&mut self, id: &str, cooldown_minutes: u64, now_epoch_secs: i64) {
        let secs = (cooldown_minutes.max(1) as i64).saturating_mul(60);
        self.dismissed_until.insert(id.to_string(), now_epoch_secs + secs);
    }

    pub fn reset_dismissals(&mut self) {
        self.dismissed_until.clear();
    }

    fn prune_expired(&mut self, now_epoch_secs: i64) {
        self.dismissed_until.retain(|_, exp| *exp > now_epoch_secs);
    }

    pub fn evaluate(
        &mut self,
        cfg: &ProactiveConfig,
        hw: &HardwareInfo,
        reminders: &[ReminderRecord],
        todos: &[TodoRecord],
        now_utc: DateTime<Utc>,
        local_hour: u32,
        ignore_quiet_hours: bool,
    ) -> ProactiveReport {
        let now_epoch = now_utc.timestamp();
        self.prune_expired(now_epoch);
        let quiet = is_in_quiet_hours(local_hour, cfg.quiet_hours_start, cfg.quiet_hours_end);
        let window = format!("{:02}:00–{:02}:00", cfg.quiet_hours_start % 24, cfg.quiet_hours_end % 24);

        if !self.enabled || (quiet && !ignore_quiet_hours) {
            return ProactiveReport {
                enabled: self.enabled,
                quiet_hours_active: quiet,
                quiet_hours_window: window,
                suggestions: vec![],
                dismissed_count: self.dismissed_until.len(),
            };
        }

        let mut candidates: Vec<Suggestion> = Vec::new();

        // 1. Due / upcoming reminders within 30 minutes.
        for r in reminders.iter().filter(|r| r.status == "active") {
            if let Ok(due) = DateTime::parse_from_rfc3339(&r.due_at) {
                let delta_min = (due.with_timezone(&Utc).timestamp() - now_epoch) / 60;
                if delta_min <= 30 {
                    let id = format!("reminder:{}", r.id);
                    let (sev, title) = if delta_min <= 0 {
                        ("warn", format!("Due now: {}", r.title))
                    } else {
                        ("info", format!("Upcoming in {} min: {}", delta_min, r.title))
                    };
                    candidates.push(Suggestion {
                        id,
                        category: "reminder".into(),
                        severity: sev.into(),
                        title,
                        detail: format!("Kind: {} · scheduled {}", r.kind, &r.due_at[..r.due_at.len().min(16)]),
                    });
                }
            }
        }

        // 2. Low disk warning (protects Windows C: drive / phone storage).
        if hw.disk_free_gb > 0.0 && hw.disk_free_gb < cfg.low_disk_warn_gb {
            candidates.push(Suggestion {
                id: "system:low_disk".into(),
                category: "system".into(),
                severity: "warn".into(),
                title: format!("Low free disk space ({:.1} GB)", hw.disk_free_gb),
                detail: "Store large AI model packs on a secondary drive or remove unused models.".into(),
            });
        }

        // 3. Low free RAM warning.
        if hw.ram_available_gb > 0.0 && hw.ram_available_gb < cfg.low_ram_warn_gb {
            candidates.push(Suggestion {
                id: "system:low_ram".into(),
                category: "system".into(),
                severity: "warn".into(),
                title: format!("Low available RAM ({:.1} GB)", hw.ram_available_gb),
                detail: "Keep tier_0 (0.8B) selected or stop the local AI engine when idle.".into(),
            });
        }

        // 4. High-priority open to-dos.
        for t in todos.iter().filter(|t| !t.completed && t.priority == "high") {
            candidates.push(Suggestion {
                id: format!("todo:{}", t.id),
                category: "todo".into(),
                severity: "info".into(),
                title: format!("High-priority task: {}", t.title),
                detail: "Open Productivity tab to check it off when complete.".into(),
            });
        }

        let max_n = cfg.max_suggestions.max(1);
        let filtered: Vec<Suggestion> = candidates
            .into_iter()
            .filter(|s| !self.dismissed_until.contains_key(&s.id))
            .take(max_n)
            .collect();

        ProactiveReport {
            enabled: self.enabled,
            quiet_hours_active: quiet,
            quiet_hours_window: window,
            suggestions: filtered,
            dismissed_count: self.dismissed_until.len(),
        }
    }

    pub fn current_local_hour() -> u32 {
        chrono::Local::now().hour()
    }
}
