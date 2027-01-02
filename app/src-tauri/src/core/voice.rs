use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use super::config::{AppConfig, VoiceConfig};
use super::models::models_dir;
use super::sidecar::safe_thread_count;

const MAX_TTS_CHARS: usize = 1000;
const MAX_WAV_BYTES: u64 = 32 * 1024 * 1024; // 32 MiB cap for local voice clips

#[derive(Debug, Clone, Serialize)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct VoiceStatus {
    pub enabled: bool,
    pub muted: bool,
    pub listening: bool,
    pub speaking: bool,
    pub echo_suppression: bool,
    pub echo_guard_active: bool,
    pub push_to_talk_shortcut: String,
    pub wake_word_enabled: bool,
    pub tts_enabled: bool,
    pub tts_backend: String,
    pub tts_available: bool,
    pub whisper_binary_found: bool,
    pub whisper_binary_path: Option<String>,
    pub stt_model_name: String,
    pub stt_model_found: bool,
    pub stt_model_path: Option<String>,
    pub selected_mic: Option<String>,
    pub input_devices: Vec<AudioDevice>,
    pub last_error: Option<String>,
}

/// Validates a push-to-talk shortcut string like "Ctrl+Alt+J" or "Alt+Space".
/// Rejects empty strings or single bare keys that would break normal typing.
pub fn validate_shortcut(shortcut: &str) -> Result<String, String> {
    let trimmed = shortcut.trim();
    if trimmed.is_empty() {
        return Err("Shortcut cannot be empty.".into());
    }
    let parts: Vec<&str> = trimmed.split('+').map(|p| p.trim()).collect();
    if parts.len() < 2 || parts.iter().any(|p| p.is_empty()) {
        return Err("Shortcut must include at least one modifier and one key (e.g. Ctrl+Alt+J).".into());
    }
    let valid_mods = ["ctrl", "control", "alt", "option", "shift", "meta", "super", "cmd"];
    let mods = &parts[..parts.len() - 1];
    if !mods.iter().all(|m| valid_mods.contains(&m.to_lowercase().as_str())) {
        return Err(format!("Unsupported modifier in shortcut '{trimmed}'. Use Ctrl, Alt, Shift, or Meta."));
    }
    let key = parts[parts.len() - 1];
    if key.chars().count() > 12 {
        return Err(format!("Invalid key '{key}' in shortcut."));
    }
    Ok(parts.join("+"))
}

/// Strips control characters and bounds length so TTS cannot hang or inject control sequences.
pub fn sanitize_tts_text(raw: &str) -> String {
    raw.chars()
        .filter(|c| !c.is_control() || *c == ' ' || *c == '\n')
        .collect::<String>()
        .replace('\n', " ")
        .trim()
        .chars()
        .take(MAX_TTS_CHARS)
        .collect()
}

/// Returns (program, fixed_args, env_pair) for safe OS-native TTS without shell string interpolation.
pub fn build_os_tts_command(
    text: &str,
    os_name: &str,
    linux_tool: Option<&str>,
) -> Option<(String, Vec<String>, Option<(String, String)>)> {
    let clean = sanitize_tts_text(text);
    if clean.is_empty() {
        return None;
    }
    match os_name {
        "windows" => Some((
            "powershell".to_string(),
            vec![
                "-NoProfile".to_string(),
                "-NonInteractive".to_string(),
                "-Command".to_string(),
                "$t=$env:JARVIS_TTS_TEXT; if($t){ Add-Type -AssemblyName System.Speech; $s=New-Object System.Speech.Synthesis.SpeechSynthesizer; $s.Speak($t) }".to_string(),
            ],
            Some(("JARVIS_TTS_TEXT".to_string(), clean)),
        )),
        "macos" => Some((
            "say".to_string(),
            vec!["--".to_string(), clean],
            None,
        )),
        "linux" => match linux_tool {
            Some("espeak-ng") => Some((
                "espeak-ng".to_string(),
                vec!["--".to_string(), clean],
                None,
            )),
            Some("spd-say") => Some((
                "spd-say".to_string(),
                vec!["--".to_string(), clean],
                None,
            )),
            _ => None,
        },
        _ => None,
    }
}

fn find_in_path(exe_name: &str) -> Option<PathBuf> {
    let path_var = std::env::var("PATH").ok()?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(exe_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

pub fn find_whisper_binary(data_dir: &Path) -> Option<PathBuf> {
    let names: &[&str] = if cfg!(windows) {
        &["whisper-cli.exe", "main.exe"]
    } else {
        &["whisper-cli", "whisper-cpp"]
    };
    for name in names {
        let local = data_dir.join("bin").join(name);
        if local.is_file() {
            return Some(local);
        }
    }
    if let Ok(custom) = std::env::var("JARVIS_WHISPER_BIN") {
        let p = PathBuf::from(custom);
        if p.is_file() {
            return Some(p);
        }
    }
    for name in names {
        if let Some(p) = find_in_path(name) {
            return Some(p);
        }
    }
    None
}

pub fn find_stt_model(data_dir: &Path, stt_model_name: &str) -> Option<PathBuf> {
    let mdir = models_dir(data_dir);
    let base = stt_model_name.trim_start_matches("whisper-");
    let candidates = [
        format!("{stt_model_name}.bin"),
        format!("ggml-{base}.bin"),
        format!("{stt_model_name}.gguf"),
    ];
    for c in &candidates {
        let p = mdir.join(c);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn detect_linux_tts_tool() -> Option<&'static str> {
    if find_in_path("espeak-ng").is_some() {
        Some("espeak-ng")
    } else if find_in_path("spd-say").is_some() {
        Some("spd-say")
    } else {
        None
    }
}

fn tts_backend_info() -> (String, bool) {
    if cfg!(target_os = "windows") {
        ("windows-sapi".into(), find_in_path("powershell").is_some() || find_in_path("powershell.exe").is_some())
    } else if cfg!(target_os = "macos") {
        ("macos-say".into(), find_in_path("say").is_some())
    } else if let Some(tool) = detect_linux_tts_tool() {
        (format!("linux-{tool}"), true)
    } else {
        ("linux-none".into(), false)
    }
}

pub fn list_input_devices() -> Vec<AudioDevice> {
    #[cfg(target_os = "linux")]
    {
        if let Ok(out) = Command::new("arecord").arg("-l").output() {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                let mut devs = Vec::new();
                for line in text.lines() {
                    if line.starts_with("card ") {
                        let name = line.trim().to_string();
                        devs.push(AudioDevice {
                            id: format!("alsa-{}", devs.len()),
                            name,
                        });
                    }
                }
                return devs;
            }
        }
    }
    vec![]
}

pub struct VoiceManager {
    pub muted: bool,
    pub listening: bool,
    pub echo_suppression: bool,
    pub tts_enabled: bool,
    pub ptt_shortcut: String,
    pub selected_mic: Option<String>,
    pub last_error: Option<String>,
    tts_child: Option<Child>,
}

impl VoiceManager {
    pub fn from_config(cfg: &VoiceConfig) -> Self {
        Self {
            muted: false,
            listening: false,
            echo_suppression: cfg.echo_suppression,
            tts_enabled: cfg.tts_enabled,
            ptt_shortcut: cfg.push_to_talk_shortcut.clone(),
            selected_mic: cfg.selected_mic.clone(),
            last_error: None,
            tts_child: None,
        }
    }

    fn refresh_tts(&mut self) {
        if let Some(child) = &mut self.tts_child {
            match child.try_wait() {
                Ok(Some(_)) | Err(_) => {
                    self.tts_child = None;
                }
                Ok(None) => {}
            }
        }
    }

    pub fn is_speaking(&mut self) -> bool {
        self.refresh_tts();
        self.tts_child.is_some()
    }

    pub fn begin_listening(&mut self) -> Result<(), String> {
        self.refresh_tts();
        if self.muted {
            return Err("Microphone is muted. Unmute before starting push-to-talk.".into());
        }
        if self.echo_suppression && self.tts_child.is_some() {
            return Err("Echo guard active: wait or interrupt speech before listening.".into());
        }
        self.listening = true;
        self.last_error = None;
        Ok(())
    }

    pub fn end_listening(&mut self) {
        self.listening = false;
    }

    pub fn interrupt(&mut self) -> bool {
        self.listening = false;
        self.refresh_tts();
        if let Some(mut child) = self.tts_child.take() {
            let _ = child.kill();
            let _ = child.wait();
            return true;
        }
        false
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        if muted {
            self.listening = false;
        }
    }

    pub fn update_shortcut(&mut self, shortcut: &str) -> Result<String, String> {
        let valid = validate_shortcut(shortcut)?;
        self.ptt_shortcut = valid.clone();
        Ok(valid)
    }

    pub fn speak(&mut self, text: &str) -> Result<String, String> {
        if !self.tts_enabled {
            return Ok("TTS disabled in settings.".into());
        }
        let clean = sanitize_tts_text(text);
        if clean.is_empty() {
            return Err("Cannot speak empty text.".into());
        }

        // Interrupt any prior utterance and stop listening first (echo prevention).
        let _ = self.interrupt();

        let os_name = std::env::consts::OS;
        let linux_tool = if os_name == "linux" {
            detect_linux_tts_tool()
        } else {
            None
        };

        let Some((prog, args, env_pair)) = build_os_tts_command(&clean, os_name, linux_tool) else {
            let msg = format!(
                "No OS-native TTS engine found on {os_name}. Install espeak-ng/speech-dispatcher (Linux) or use OS speech on Windows/macOS."
            );
            self.last_error = Some(msg.clone());
            return Err(msg);
        };

        let mut cmd = Command::new(&prog);
        cmd.args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if let Some((k, v)) = env_pair {
            cmd.env(k, v);
        }

        match cmd.spawn() {
            Ok(child) => {
                self.tts_child = Some(child);
                self.last_error = None;
                Ok(format!("Speaking ({} chars) via {prog}.", clean.chars().count()))
            }
            Err(e) => {
                let msg = format!("Failed starting TTS '{prog}': {e}");
                self.last_error = Some(msg.clone());
                Err(msg)
            }
        }
    }

    pub fn transcribe_wav(
        &mut self,
        cfg: &AppConfig,
        wav_path: &Path,
        override_whisper_bin: Option<&Path>,
    ) -> Result<String, String> {
        if self.muted {
            return Err("Microphone is muted.".into());
        }
        if self.echo_suppression && self.is_speaking() {
            return Err("Echo guard active while JARVIS is speaking.".into());
        }
        if !wav_path.is_file() {
            return Err(format!("Audio file not found: {}", wav_path.display()));
        }
        let ext = wav_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        if ext != "wav" {
            return Err("Only local .wav audio files are supported for STT.".into());
        }
        let size = std::fs::metadata(wav_path).map(|m| m.len()).unwrap_or(0);
        if size == 0 || size > MAX_WAV_BYTES {
            return Err("Audio file must be between 1 byte and 32 MiB.".into());
        }

        let whisper_bin = match override_whisper_bin {
            Some(p) if p.is_file() => p.to_path_buf(),
            Some(p) => return Err(format!("whisper-cli not found at {}", p.display())),
            None => find_whisper_binary(&cfg.data_dir).ok_or_else(|| {
                "whisper.cpp binary not found. Place whisper-cli in app data bin/ or set JARVIS_WHISPER_BIN."
                    .to_string()
            })?,
        };

        let stt_name = cfg
            .current_tier()
            .map(|t| t.stt_model.as_str())
            .unwrap_or("whisper-base");
        let model_path = find_stt_model(&cfg.data_dir, stt_name).ok_or_else(|| {
            format!("STT model '{stt_name}' not found in app data models/ directory.")
        })?;

        let threads = safe_thread_count(
            std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(2),
        );

        let lang = if cfg.voice.language.is_empty() {
            "auto"
        } else {
            cfg.voice.language.as_str()
        };

        let out = Command::new(&whisper_bin)
            .arg("-m")
            .arg(&model_path)
            .arg("-f")
            .arg(wav_path)
            .arg("-l")
            .arg(lang)
            .arg("-t")
            .arg(threads.to_string())
            .arg("--no-timestamps")
            .output()
            .map_err(|e| format!("Failed executing whisper-cli: {e}"))?;

        if !out.status.success() {
            let err_txt = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(format!("whisper.cpp failed: {err_txt}"));
        }

        let transcript = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if transcript.is_empty() {
            return Err("No speech detected in audio clip.".into());
        }
        Ok(transcript)
    }

    pub fn status(&mut self, cfg: &AppConfig) -> VoiceStatus {
        let speaking = self.is_speaking();
        let (tts_backend, tts_available) = tts_backend_info();
        let whisper_bin = find_whisper_binary(&cfg.data_dir);
        let stt_model_name = cfg
            .current_tier()
            .map(|t| t.stt_model.clone())
            .unwrap_or_else(|| "whisper-base".into());
        let stt_model = find_stt_model(&cfg.data_dir, &stt_model_name);

        VoiceStatus {
            enabled: cfg.voice.enabled,
            muted: self.muted,
            listening: self.listening,
            speaking,
            echo_suppression: self.echo_suppression,
            echo_guard_active: self.echo_suppression && speaking,
            push_to_talk_shortcut: self.ptt_shortcut.clone(),
            wake_word_enabled: cfg.voice.wake_word_enabled,
            tts_enabled: self.tts_enabled,
            tts_backend,
            tts_available,
            whisper_binary_found: whisper_bin.is_some(),
            whisper_binary_path: whisper_bin.map(|p| p.display().to_string()),
            stt_model_name,
            stt_model_found: stt_model.is_some(),
            stt_model_path: stt_model.map(|p| p.display().to_string()),
            selected_mic: self.selected_mic.clone(),
            input_devices: list_input_devices(),
            last_error: self.last_error.clone(),
        }
    }
}

impl Drop for VoiceManager {
    fn drop(&mut self) {
        let _ = self.interrupt();
    }
}
