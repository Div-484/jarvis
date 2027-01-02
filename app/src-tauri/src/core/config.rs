use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::net::IpAddr;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelTier {
    pub label: String,
    pub min_total_ram_gb: f64,
    pub model_id: String,
    pub family: String,
    pub file_name: String,
    pub approx_download_gb: f64,
    pub context_length: u32,
    pub thinking_enabled: bool,
    pub stt_model: String,
    pub tts_backend: String,
    pub keep_alive_seconds: u64,
    pub license: String,
    pub sha256: Option<String>,
    pub download_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ModelsFile {
    pub schema_version: u32,
    pub tiers: BTreeMap<String, ModelTier>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmServerConfig {
    pub host: String,
    pub port: u16,
    pub path: String,
    pub timeout_seconds: u64,
    pub token_env_var: String,
    pub temperature: f32,
    pub max_tokens: u32,
}

impl LlmServerConfig {
    pub fn url(&self) -> String {
        format!("http://{}:{}{}", self.host, self.port, self.path)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    pub max_steps: u32,
    pub max_repair_attempts: u32,
    pub router_target_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageConfig {
    pub db_path: String,
    pub audit_log_path: String,
    pub allowed_search_dirs: Vec<String>,
    pub max_search_results: usize,
    pub max_file_read_bytes: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionsConfig {
    pub auto_allow: Vec<String>,
    pub require_approval: Vec<String>,
    pub disabled: Vec<String>,
    pub allow_voice_approval_for_destructive: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceConfig {
    pub enabled: bool,
    pub push_to_talk_shortcut: String,
    pub wake_word_enabled: bool,
    pub tts_enabled: bool,
    pub language: String,
    pub vad_enabled: bool,
    pub echo_suppression: bool,
    pub selected_mic: Option<String>,
    pub show_transcript_before_action: bool,
}

impl Default for VoiceConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            push_to_talk_shortcut: "Ctrl+Alt+J".into(),
            wake_word_enabled: false,
            tts_enabled: true,
            language: "auto".into(),
            vad_enabled: true,
            echo_suppression: true,
            selected_mic: None,
            show_transcript_before_action: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProactiveConfig {
    pub enabled: bool,
    pub quiet_hours_start: u32,
    pub quiet_hours_end: u32,
    pub cooldown_minutes: u64,
    pub max_suggestions: usize,
    pub low_disk_warn_gb: f64,
    pub low_ram_warn_gb: f64,
}

impl Default for ProactiveConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            quiet_hours_start: 23,
            quiet_hours_end: 7,
            cooldown_minutes: 60,
            max_suggestions: 3,
            low_disk_warn_gb: 15.0,
            low_ram_warn_gb: 2.5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OcrConfig {
    pub enabled: bool,
    pub default_lang: String,
    pub allow_screen_capture: bool,
}

impl Default for OcrConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            default_lang: "eng".into(),
            allow_screen_capture: false,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppFile {
    pub schema_version: u32,
    pub active_tier: String,
    pub offline_only: bool,
    pub llm_server: LlmServerConfig,
    pub agent: AgentConfig,
    pub storage: StorageConfig,
    pub permissions: PermissionsConfig,
    #[serde(default)]
    pub voice: VoiceConfig,
    #[serde(default)]
    pub proactive: ProactiveConfig,
    #[serde(default)]
    pub ocr: OcrConfig,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppConfig {
    pub data_dir: PathBuf,
    pub active_tier: String,
    pub offline_only: bool,
    pub llm_server: LlmServerConfig,
    pub agent: AgentConfig,
    pub db_path: PathBuf,
    pub audit_log_path: PathBuf,
    pub allowed_search_dirs: Vec<PathBuf>,
    pub max_search_results: usize,
    pub permissions: PermissionsConfig,
    pub voice: VoiceConfig,
    pub proactive: ProactiveConfig,
    pub ocr: OcrConfig,
    pub model_tiers: BTreeMap<String, ModelTier>,
}

pub fn is_loopback_host(host: &str) -> bool {
    if host.eq_ignore_ascii_case("localhost") {
        return true;
    }
    host.parse::<IpAddr>().map(|ip| ip.is_loopback()).unwrap_or(false)
}

impl AppConfig {
    pub fn load(config_dir: &Path, data_dir: &Path) -> Result<Self, String> {
        let app_raw = fs::read_to_string(config_dir.join("app.json"))
            .map_err(|e| format!("Failed reading app.json: {e}"))?;
        let models_raw = fs::read_to_string(config_dir.join("models.json"))
            .map_err(|e| format!("Failed reading models.json: {e}"))?;

        let app: AppFile = serde_json::from_str(&app_raw)
            .map_err(|e| format!("Invalid app.json: {e}"))?;
        let models: ModelsFile = serde_json::from_str(&models_raw)
            .map_err(|e| format!("Invalid models.json: {e}"))?;

        if models.tiers.is_empty() {
            return Err("models.json must define at least one tier.".into());
        }
        if !models.tiers.contains_key(&app.active_tier) {
            return Err(format!("Unknown active_tier '{}' in app.json.", app.active_tier));
        }
        if app.offline_only && !is_loopback_host(&app.llm_server.host) {
            return Err(format!(
                "Refusing non-loopback host '{}' while offline_only=true.",
                app.llm_server.host
            ));
        }

        let db_path = data_dir.join(&app.storage.db_path);
        let audit_log_path = data_dir.join(&app.storage.audit_log_path);
        let allowed_search_dirs = app
            .storage
            .allowed_search_dirs
            .iter()
            .map(|d| {
                let p = PathBuf::from(d);
                if p.is_absolute() { p } else { data_dir.join(p) }
            })
            .collect::<Vec<_>>();

        for dir in &allowed_search_dirs {
            let _ = fs::create_dir_all(dir);
        }
        if let Some(parent) = db_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Some(parent) = audit_log_path.parent() {
            let _ = fs::create_dir_all(parent);
        }

        Ok(Self {
            data_dir: data_dir.to_path_buf(),
            active_tier: app.active_tier,
            offline_only: app.offline_only,
            llm_server: app.llm_server,
            agent: app.agent,
            db_path,
            audit_log_path,
            allowed_search_dirs,
            max_search_results: app.storage.max_search_results.max(1),
            permissions: app.permissions,
            voice: app.voice,
            proactive: app.proactive,
            ocr: app.ocr,
            model_tiers: models.tiers,
        })
    }

    pub fn current_tier(&self) -> Option<&ModelTier> {
        self.model_tiers.get(&self.active_tier)
    }
}
