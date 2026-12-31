use serde::Serialize;

use super::config::PermissionsConfig;

const VALID_LEVELS: &[&str] = &["read", "navigate", "write", "execute", "sensitive", "external"];
const DESTRUCTIVE_LEVELS: &[&str] = &["execute", "sensitive"];

#[derive(Debug, Clone, Serialize)]
pub struct GateDecision {
    pub allowed: bool,
    pub requires_approval: bool,
    pub reason: String,
}

pub fn evaluate_permission(
    cfg: &PermissionsConfig,
    tool_name: &str,
    level: &str,
    channel: &str,
) -> GateDecision {
    if !VALID_LEVELS.contains(&level) {
        return GateDecision {
            allowed: false,
            requires_approval: false,
            reason: format!("Unknown permission level '{level}' blocked (fail-closed)."),
        };
    }

    if cfg.disabled.iter().any(|l| l == level) {
        return GateDecision {
            allowed: false,
            requires_approval: false,
            reason: format!("Permission level '{level}' is disabled by offline-first policy."),
        };
    }

    if cfg.auto_allow.iter().any(|l| l == level) {
        return GateDecision {
            allowed: true,
            requires_approval: false,
            reason: format!("Auto-allowed level '{level}'."),
        };
    }

    if cfg.require_approval.iter().any(|l| l == level) {
        if channel == "voice"
            && DESTRUCTIVE_LEVELS.contains(&level)
            && !cfg.allow_voice_approval_for_destructive
        {
            return GateDecision {
                allowed: false,
                requires_approval: true,
                reason: format!(
                    "Voice alone cannot approve '{level}' action ({tool_name}). Confirm on screen."
                ),
            };
        }
        return GateDecision {
            allowed: false,
            requires_approval: true,
            reason: format!("Approval required before executing '{level}' action ({tool_name})."),
        };
    }

    GateDecision {
        allowed: false,
        requires_approval: false,
        reason: format!("Fail-closed: level '{level}' not listed in policy."),
    }
}
