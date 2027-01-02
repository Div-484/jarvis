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
pub struct WavInfo {
    pub channels: u16,
    pub sample_rate: u32,
    pub bits_per_sample: u16,
    pub data_bytes: usize,
}

/// Validates a minimal standard PCM RIFF/WAVE payload before writing or passing to whisper.cpp.
pub fn validate_wav_bytes(bytes: &[u8]) -> Result<WavInfo, String> {
    if bytes.is_empty() || bytes.len() as u64 > MAX_WAV_BYTES {
        return Err("Audio clip must be between 1 byte and 32 MiB.".into());
    }
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("Invalid WAV header (expected RIFF/WAVE).".into());
    }
    let mut pos = 12usize;
    let mut fmt: Option<(u16, u16, u32, u16)> = None;
    let mut data_bytes: Option<usize> = None;

    while pos + 8 <= bytes.len() {
        let chunk_id = &bytes[pos..pos + 4];
        let chunk_size = u32::from_le_bytes([
            bytes[pos + 4],
            bytes[pos + 5],
            bytes[pos + 6],
            bytes[pos + 7],
        ]) as usize;
        let payload_start = pos + 8;
        let payload_end = payload_start.saturating_add(chunk_size);
        if payload_end > bytes.len() {
            return Err("Truncated WAV chunk.".into());
        }
        if chunk_id == b"fmt " && chunk_size >= 16 {
            let audio_format = u16::from_le_bytes([bytes[payload_start], bytes[payload_start + 1]]);
            let channels = u16::from_le_bytes([bytes[payload_start + 2], bytes[payload_start + 3]]);
            let sample_rate = u32::from_le_bytes([
                bytes[payload_start + 4],
                bytes[payload_start + 5],
                bytes[payload_start + 6],
                bytes[payload_start + 7],
            ]);
            let bits_per_sample =
                u16::from_le_bytes([bytes[payload_start + 14], bytes[payload_start + 15]]);
            fmt = Some((audio_format, channels, sample_rate, bits_per_sample));
        } else if chunk_id == b"data" {
            data_bytes = Some(chunk_size);
            break;
        }
        // Chunks are word-aligned (padded to even byte boundary).
        pos = payload_end + (chunk_size % 2);
    }

    let (audio_format, channels, sample_rate, bits_per_sample) =
        fmt.ok_or_else(|| "WAV missing fmt chunk.".to_string())?;
    let data_len = data_bytes.ok_or_else(|| "WAV missing data chunk.".to_string())?;
    if audio_format != 1 {
        return Err("Only uncompressed PCM WAV (format 1) is supported.".into());
    }
    if channels != 1 && channels != 2 {
        return Err(format!("Unsupported channel count {channels} (expected 1 or 2)."));
    }
    if !(8_000..=48_000).contains(&sample_rate) {
        return Err(format!("Unsupported sample rate {sample_rate} Hz."));
    }
    if bits_per_sample != 16 {
        return Err(format!("Unsupported bit depth {bits_per_sample} (expected 16-bit PCM)."));
    }
    if data_len == 0 {
        return Err("Recorded audio clip contains no samples.".into());
    }
    Ok(WavInfo {
        channels,
        sample_rate,
        bits_per_sample,
        data_bytes: data_len,
    })
}

/// Validates and normalizes STT language code for whisper.cpp (`auto`, `en`, `hi`).
pub fn validate_stt_language(raw: &str) -> Result<String, String> {
    let lower = raw.trim().to_lowercase();
    match lower.as_str() {
        "" | "auto" => Ok("auto".into()),
        "en" | "english" => Ok("en".into()),
        "hi" | "hindi" => Ok("hi".into()),
        "hinglish" | "en-hi" => Ok("auto".into()),
        _ => Err(format!("Unsupported STT language '{raw}'. Use auto, en, hi, or hinglish.")),
    }
}

/// Ephemeral temp WAV file that is guaranteed deleted when dropped (zero voice audio left on disk).
pub struct TempWavGuard {
    path: PathBuf,
}

impl TempWavGuard {
    pub fn write(data_dir: &Path, wav_bytes: &[u8]) -> Result<Self, String> {
        let tmp_dir = data_dir.join("tmp");
        std::fs::create_dir_all(&tmp_dir)
            .map_err(|e| format!("Failed creating temp voice dir: {e}"))?;
        let path = tmp_dir.join(format!("jarvis_ptt_{}.wav", uuid::Uuid::new_v4().simple()));
        #[cfg(unix)]
        {
            use std::io::Write;
            use std::os::unix::fs::OpenOptionsExt;
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&path)
                .map_err(|e| format!("Failed creating temp WAV: {e}"))?;
            file.write_all(wav_bytes)
                .map_err(|e| format!("Failed writing temp WAV: {e}"))?;
        }
        #[cfg(not(unix))]
        {
            std::fs::write(&path, wav_bytes)
                .map_err(|e| format!("Failed writing temp WAV: {e}"))?;
        }
        Ok(Self { path })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempWavGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct VoiceStatus {
    pub enabled: bool,
    pub muted: bool,
    pub listening: bool,
    pub speaking: bool,
    pub vad_enabled: bool,
    pub language: String,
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
        format!("ggml-{base}-q5_0.bin"),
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
    pub vad_enabled: bool,
    pub language: String,
    pub echo_suppression: bool,
    pub tts_enabled: bool,
    pub ptt_shortcut: String,
    pub selected_mic: Option<String>,
    pub last_error: Option<String>,
    tts_child: Option<Child>,
}

impl VoiceManager {
    pub fn from_config(cfg: &VoiceConfig) -> Self {
        let lang = validate_stt_language(&cfg.language).unwrap_or_else(|_| "auto".into());
        Self {
            muted: false,
            listening: false,
            vad_enabled: cfg.vad_enabled,
            language: lang,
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

    pub fn update_language(&mut self, raw: &str) -> Result<String, String> {
        let valid = validate_stt_language(raw)?;
        self.language = valid.clone();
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

    pub fn transcribe_wav_bytes(
        &mut self,
        cfg: &AppConfig,
        wav_bytes: &[u8],
        override_whisper_bin: Option<&Path>,
    ) -> Result<String, String> {
        self.end_listening();
        if self.muted {
            return Err("Microphone is muted.".into());
        }
        if self.echo_suppression && self.is_speaking() {
            return Err("Echo guard active while JARVIS is speaking.".into());
        }
        let _info = validate_wav_bytes(wav_bytes)?;
        let guard = TempWavGuard::write(&cfg.data_dir, wav_bytes)?;
        // TempWavGuard deletes the recorded clip immediately upon returning or panicking.
        self.transcribe_wav(cfg, guard.path(), override_whisper_bin)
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

        let lang = if self.language.is_empty() {
            "auto"
        } else {
            self.language.as_str()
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
            vad_enabled: self.vad_enabled,
            language: self.language.clone(),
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
