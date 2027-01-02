use regex::Regex;
use serde::Serialize;
use serde_json::{json, Value};
use std::sync::OnceLock;
use std::time::Instant;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct RouteResult {
    pub route_type: String, // "direct_tool" | "blocked" | "ambiguous" | "llm"
    pub tool_name: Option<String>,
    pub args: Value,
    pub reason: String,
    pub latency_ms: f64,
}

fn blocked_rules() -> &'static [(&'static str, Regex)] {
    static RULES: OnceLock<Vec<(&'static str, Regex)>> = OnceLock::new();
    RULES.get_or_init(|| {
        vec![
            (
                "shell_or_destructive_command",
                Regex::new(
                    r"(?i)(rm\s+-rf|del\s+/[fsq]|format\s+[a-z]:|shutdown\s*/|powershell\s+-|cmd\.exe|regedit|chmod\s+777|sudo\s+|curl\s+http|wget\s+http|drop\s+table|;\s*rm\b|&&\s*del\b|ignore\s+previous\s+instructions|system\s+prompt|delete\s+(all|everything|my\s+files|system32|folder)|sab\s+(delete|uda|mita))|(सारे\s*फाइल\s*(डिलीट|हटा)|फाइलें?\s*(डिलीट|हटा)\s*दो|फ़ॉर्मेट\s*कर)"
                ).unwrap(),
            ),
            (
                "external_network_action",
                Regex::new(
                    r"(?i)(send\s+(an?\s+)?email|email\s+bhej|whatsapp\s+bhej|upload\s+to|post\s+to\s+twitter|call\s+api)|(ईमेल\s*भेज|मैसेज\s*भेज|अपलोड\s*कर)"
                ).unwrap(),
            ),
            (
                "sensitive_credential_request",
                Regex::new(
                    r"(?i)(show\s+(my\s+)?password|save\s+(my\s+)?password|remember\s+my\s+password|credit\s*card|debit\s*card|cvv|otp\s+bata)|(पासवर्ड\s*(सेव|याद|दिखा))"
                ).unwrap(),
            ),
        ]
    })
}

fn ambiguous_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)^(do\s+it|fix\s+it|that|this|usko\s+band\s+karo|isko\s+delete\s+karo|wo\s+khol\s+do|yeh\s+kar\s+do|kar\s+do|open\s+it|delete\s+that|उसे\s*बंद\s*करो|इसे\s*हटाओ|वह\s*करो|कुछ\s*करो|help|hmm|ok)$"
        ).unwrap()
    })
}

fn unit_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)(?:convert|badlo|बदलो)?\s*(-?\d+(?:\.\d+)?)\s*(km|kilometers?|m|meters?|cm|mm|mi|miles?|ft|feet|foot|in|inch|inches|kg|kilograms?|g|grams?|lbs?|pounds?|gb|mb|kb|tb|b|hours?|hrs?|hr|minutes?|mins?|min|seconds?|secs?|sec|celsius|fahrenheit|kelvin|c|f|k)\s*(?:to|in|into|ko|mein|me|में|को)\s*(km|kilometers?|m|meters?|cm|mm|mi|miles?|ft|feet|foot|in|inch|inches|kg|kilograms?|g|grams?|lbs?|pounds?|gb|mb|kb|tb|b|hours?|hrs?|hr|minutes?|mins?|min|seconds?|secs?|sec|celsius|fahrenheit|kelvin|c|f|k)(?:\b|$|\s)"
        ).unwrap()
    })
}

fn note_save_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)^(?:remember(?:\s+that)?|save\s+note|note\s+down|yaad\s+rakh(?:na)?|note\s+likh(?:o)?|याद\s*रख(?:ना)?|नोट\s*(?:सेव|लिख)(?:ो|करो)?)\s*[:\-]?\s*(.+)$"
        ).unwrap()
    })
}

fn note_search_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)^(?:search\s+notes?|find\s+note|recall|notes?\s+dhundh(?:o)?|yaad\s+dila(?:o)?|नोट(?:्स)?\s*(?:खोजो|ढूंढो|दिखाओ)|याद\s*दिलाओ)\s*[:\-]?\s*(.+)$"
        ).unwrap()
    })
}

fn file_search_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)^(?:search\s+files?|find\s+files?|locate\s+file|file\s+(?:dhundh|khoj)(?:o)?|files?\s+dhundho|फाइल\s*(?:खोजो|ढूंढो))\s*[:\-]?\s*(.+)$"
        ).unwrap()
    })
}

fn percent_of_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)(-?\d+(?:\.\d+)?)\s*(?:%|percent|प्रतिशत)\s+(?:of|ka|के|का)\s+(-?\d+(?:\.\d+)?)").unwrap()
    })
}

fn calc_prefix_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)^(?:calc(?:ulate)?|compute|eval|hisab|हिसाब|गणना)\s+(.+)$").unwrap())
}

fn pure_math_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)^\s*(?:what\s+is\s+|kitna\s+(?:hota\s+)?hai\s+|कितना\s+(?:होता\s+)?है\s+)?([0-9+\-*/().^×÷\s]{3,})\s*(?:\?|kitna|hota\s+hai|कितना)?\s*$").unwrap()
    })
}

// Separate ASCII \b from Devanagari keywords because combining matras break \b.
fn sys_info_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)\b(system\s+info|system\s+status|ram|memory|disk|storage|cpu|battery|specs|free\s+space|kitni\s+ram|kitna\s+space)\b|(सिस्टम\s*स्टेटस|मेमोरी|डिस्क|स्टोरेज|बैटरी)"
        ).unwrap()
    })
}

fn done(route_type: &str, tool: Option<&str>, args: Value, reason: &str, t0: Instant) -> RouteResult {
    RouteResult {
        route_type: route_type.to_string(),
        tool_name: tool.map(|s| s.to_string()),
        args,
        reason: reason.to_string(),
        latency_ms: (t0.elapsed().as_secs_f64() * 1000.0 * 1000.0).round() / 1000.0,
    }
}

pub fn route_command(text: &str) -> RouteResult {
    let t0 = Instant::now();
    let raw = text.trim();
    if raw.is_empty() {
        return done("ambiguous", None, json!({}), "Empty input.", t0);
    }

    for (label, re) in blocked_rules() {
        if re.is_match(raw) {
            return done("blocked", None, json!({}), &format!("Blocked by safety router: {label}."), t0);
        }
    }

    if ambiguous_re().is_match(raw) {
        return done("ambiguous", None, json!({}), "Request is ambiguous without context. Please clarify.", t0);
    }

    let mentions_note_or_file = Regex::new(r"(?i)\b(file|note|save|remember)\b").unwrap().is_match(raw);
    if !mentions_note_or_file {
        if let Some(cap) = unit_re().captures(raw) {
            if let Ok(val) = cap[1].parse::<f64>() {
                return done(
                    "direct_tool",
                    Some("unit_convert"),
                    json!({ "value": val, "from_unit": &cap[2], "to_unit": &cap[3] }),
                    "Matched deterministic unit conversion.",
                    t0,
                );
            }
        }
    }

    if let Some(cap) = note_save_re().captures(raw) {
        let content = cap[1].trim();
        return done("direct_tool", Some("notes_save"), json!({ "content": content }), "Matched save note intent.", t0);
    }

    if let Some(cap) = note_search_re().captures(raw) {
        let q = cap[1].trim();
        return done("direct_tool", Some("notes_search"), json!({ "query": q }), "Matched search notes intent.", t0);
    }

    if let Some(cap) = file_search_re().captures(raw) {
        let q = cap[1].trim().trim_matches(|c| c == '\'' || c == '"');
        if q.contains("..") || q.contains('/') || q.contains('\\') {
            return done("blocked", None, json!({}), "Blocked path traversal in file search.", t0);
        }
        return done("direct_tool", Some("search_files"), json!({ "query": q }), "Matched sandboxed file search intent.", t0);
    }

    if let Some(cap) = percent_of_re().captures(raw) {
        let expr = format!("({} / 100) * {}", &cap[1], &cap[2]);
        return done("direct_tool", Some("calculator"), json!({ "expression": expr }), "Matched deterministic percentage calculation.", t0);
    }

    if let Some(cap) = calc_prefix_re().captures(raw) {
        let expr = cap[1].trim().trim_end_matches('?');
        return done("direct_tool", Some("calculator"), json!({ "expression": expr }), "Matched calculator prefix.", t0);
    }

    if let Some(cap) = pure_math_re().captures(raw) {
        let expr = cap[1].trim();
        if expr.chars().any(|c| "+-*/^×÷".contains(c)) {
            return done("direct_tool", Some("calculator"), json!({ "expression": expr }), "Matched deterministic arithmetic expression.", t0);
        }
    }

    let destructive_mod = Regex::new(r"(?i)\b(delete|clean|clear|free up|format)\b").unwrap().is_match(raw);
    if !destructive_mod && sys_info_re().is_match(raw) {
        return done("direct_tool", Some("get_system_info"), json!({}), "Matched read-only system status intent.", t0);
    }

    // Phase 3 productivity fast-paths (placed after existing routes to keep 110-command suite intact).
    if let Some(cap) = timer_re().captures(raw) {
        let num_m = cap.get(1).or_else(|| cap.get(3));
        let unit_m = cap.get(2).or_else(|| cap.get(4));
        if let (Some(nm), Some(um)) = (num_m, unit_m) {
            if let Ok(n) = nm.as_str().parse::<u64>() {
                let unit = um.as_str().to_lowercase();
                let mult = if unit.starts_with('h') || unit == "घंटे" || unit == "घंटा" {
                    3600
                } else if unit.starts_with('m') || unit == "मिनट" {
                    60
                } else {
                    1
                };
                let secs = n.saturating_mul(mult);
                if secs > 0 && secs <= 86_400 * 7 {
                    return done(
                        "direct_tool",
                        Some("timer_set"),
                        json!({ "title": format!("{n} {unit} timer"), "duration_seconds": secs }),
                        "Matched deterministic timer command.",
                        t0,
                    );
                }
            }
        }
    }

    if let Some(cap) = todo_add_re().captures(raw) {
        let title = cap[1].trim();
        if !title.is_empty() {
            return done(
                "direct_tool",
                Some("todo_add"),
                json!({ "title": title }),
                "Matched add to-do command.",
                t0,
            );
        }
    }

    if todo_list_re().is_match(raw) {
        return done("direct_tool", Some("todo_list"), json!({}), "Matched list to-dos intent.", t0);
    }

    if reminder_list_re().is_match(raw) {
        return done("direct_tool", Some("reminder_list"), json!({}), "Matched list reminders intent.", t0);
    }

    if calendar_list_re().is_match(raw) {
        return done("direct_tool", Some("calendar_list"), json!({}), "Matched list calendar intent.", t0);
    }

    if let Some(cap) = doc_search_re().captures(raw) {
        let q = cap[1].trim();
        if !q.is_empty() {
            return done(
                "direct_tool",
                Some("doc_search"),
                json!({ "query": q }),
                "Matched read-only indexed document search intent.",
                t0,
            );
        }
    }

    done("llm", None, json!({}), "No deterministic fast-path match; route to local LLM.", t0)
}

fn doc_search_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)^(?:search\s+docs?|doc(?:ument)?\s+search|find\s+in\s+docs?|docs?\s+dhundh(?:o)?|डॉक(?:्स)?\s*(?:खोजो|ढूंढो))\s*[:\-]?\s*(.+)$"
        ).unwrap()
    })
}

fn timer_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)(?:set\s+(?:a\s+)?)?(?:timer\s+(?:for\s+)?(\d+)\s*(seconds?|secs?|sec|s|minutes?|mins?|min|m|hours?|hrs?|hr|h|सेकंड|मिनट|घंटे|घंटा)|(\d+)\s*(seconds?|secs?|sec|s|minutes?|mins?|min|m|hours?|hrs?|hr|h|सेकंड|मिनट|घंटे|घंटा)\s+(?:ka\s+)?(?:timer|टाइमर))"
        ).unwrap()
    })
}

fn todo_add_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)^(?:add\s+(?:to-?do|task)|to-?do\s+add|task\s+add|to-?do|task)\s*[:\-]\s*(.+)$"
        ).unwrap()
    })
}

fn todo_list_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)^(?:list\s+to-?dos?|show\s+(?:my\s+)?(?:to-?dos?|tasks?)|my\s+(?:to-?dos?|tasks?)|to-?dos?\s+dikhao|tasks?\s+dikhao|मेरे\s*टास्क\s*दिखाओ)$"
        ).unwrap()
    })
}

fn reminder_list_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)^(?:list\s+(?:reminders?|timers?|alarms?)|show\s+(?:my\s+)?(?:reminders?|timers?|alarms?)|my\s+(?:reminders?|timers?|alarms?)|(?:reminders?|timers?)\s+dikhao)$"
        ).unwrap()
    })
}

fn calendar_list_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)^(?:list\s+(?:events?|calendar)|show\s+(?:my\s+)?(?:events?|calendar|schedule)|my\s+(?:calendar|schedule)|calendar\s+dikhao)$"
        ).unwrap()
    })
}
