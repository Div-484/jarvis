use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Instant;

use super::config::{is_loopback_host, AppConfig};
use super::models::{find_llama_server_binary, models_dir};

#[derive(Debug, Clone, Serialize)]
pub struct SidecarStatus {
    pub running: bool,
    pub pid: Option<u32>,
    pub binary_found: bool,
    pub binary_path: Option<String>,
    pub active_model: Option<String>,
    pub endpoint: String,
    pub uptime_seconds: Option<u64>,
    pub threads: usize,
}

/// Reserve 1-2 CPU cores on laptops so inference never freezes the OS UI.
pub fn safe_thread_count(logical_cores: usize) -> usize {
    match logical_cores {
        0..=2 => 1,
        3..=4 => logical_cores - 1,
        n => (n - 2).min(8),
    }
}

pub struct SidecarManager {
    child: Option<Child>,
    started_at: Option<Instant>,
    active_model: Option<String>,
    last_threads: usize,
}

impl Default for SidecarManager {
    fn default() -> Self {
        Self::new()
    }
}

impl SidecarManager {
    pub fn new() -> Self {
        Self {
            child: None,
            started_at: None,
            active_model: None,
            last_threads: safe_thread_count(
                std::thread::available_parallelism()
                    .map(|n| n.get())
                    .unwrap_or(2),
            ),
        }
    }

    fn refresh_exited(&mut self) {
        if let Some(child) = &mut self.child {
            match child.try_wait() {
                Ok(Some(_)) | Err(_) => {
                    self.child = None;
                    self.started_at = None;
                    self.active_model = None;
                }
                Ok(None) => {}
            }
        }
    }

    pub fn status(&mut self, cfg: &AppConfig) -> SidecarStatus {
        self.refresh_exited();
        let bin = find_llama_server_binary(&cfg.data_dir);
        SidecarStatus {
            running: self.child.is_some(),
            pid: self.child.as_ref().map(|c| c.id()),
            binary_found: bin.is_some(),
            binary_path: bin.map(|p| p.display().to_string()),
            active_model: self.active_model.clone(),
            endpoint: cfg.llm_server.url(),
            uptime_seconds: self.started_at.map(|t| t.elapsed().as_secs()),
            threads: self.last_threads,
        }
    }

    pub fn start(
        &mut self,
        cfg: &AppConfig,
        token: &str,
        override_binary: Option<&Path>,
    ) -> Result<SidecarStatus, String> {
        self.refresh_exited();
        if self.child.is_some() {
            return Ok(self.status(cfg));
        }

        if cfg.offline_only && !is_loopback_host(&cfg.llm_server.host) {
            return Err("Refusing to bind llama-server to a non-loopback host.".into());
        }

        let tier = cfg
            .current_tier()
            .ok_or_else(|| "Active model tier not found in config.".to_string())?;
        let model_path = models_dir(&cfg.data_dir).join(&tier.file_name);
        if !model_path.is_file() {
            return Err(format!(
                "Model '{}' is not installed at {}. Import it first from disk/USB.",
                tier.file_name,
                model_path.display()
            ));
        }

        let binary_path: PathBuf = match override_binary {
            Some(p) if p.is_file() => p.to_path_buf(),
            Some(p) => return Err(format!("Specified llama-server binary not found: {}", p.display())),
            None => find_llama_server_binary(&cfg.data_dir).ok_or_else(|| {
                "llama-server binary not found. Place it in app data bin/ folder or set JARVIS_LLAMA_SERVER_BIN."
                    .to_string()
            })?,
        };

        let threads = safe_thread_count(
            std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(2),
        );

        let mut cmd = Command::new(&binary_path);
        cmd.arg("--model")
            .arg(&model_path)
            .arg("--host")
            .arg(&cfg.llm_server.host)
            .arg("--port")
            .arg(cfg.llm_server.port.to_string())
            .arg("--ctx-size")
            .arg(tier.context_length.to_string())
            .arg("--threads")
            .arg(threads.to_string())
            .arg("--no-webui")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        if !token.is_empty() {
            cmd.arg("--api-key").arg(token);
        }

        let child = cmd
            .spawn()
            .map_err(|e| format!("Failed launching llama-server ({}): {e}", binary_path.display()))?;

        self.child = Some(child);
        self.started_at = Some(Instant::now());
        self.active_model = Some(tier.file_name.clone());
        self.last_threads = threads;

        Ok(self.status(cfg))
    }

    pub fn stop(&mut self) -> Result<bool, String> {
        self.refresh_exited();
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
            self.started_at = None;
            self.active_model = None;
            return Ok(true);
        }
        Ok(false)
    }
}

impl Drop for SidecarManager {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
