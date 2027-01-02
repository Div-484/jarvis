use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::config::AppConfig;
use super::docs::scan_injection_flags;

const MAX_IMAGE_BYTES: u64 = 20 * 1024 * 1024; // 20 MiB cap
const ALLOWED_IMAGE_EXTS: &[&str] = &["png", "jpg", "jpeg", "webp", "bmp", "tif", "tiff"];

#[derive(Debug, Clone, Serialize)]
pub struct OcrStatus {
    pub enabled: bool,
    pub allow_screen_capture: bool,
    pub tesseract_found: bool,
    pub tesseract_path: Option<String>,
    pub languages: Vec<String>,
    pub license: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct OcrResult {
    pub source_label: String,
    pub lang: String,
    pub text: String,
    pub untrusted_flags: Vec<String>,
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

pub fn find_tesseract_binary(data_dir: &Path) -> Option<PathBuf> {
    let names: &[&str] = if cfg!(windows) {
        &["tesseract.exe"]
    } else {
        &["tesseract"]
    };
    for name in names {
        let local = data_dir.join("bin").join(name);
        if local.is_file() {
            return Some(local);
        }
    }
    if let Ok(custom) = std::env::var("JARVIS_TESSERACT_BIN") {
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

pub fn validate_ocr_lang(raw: &str) -> Result<String, String> {
    let clean = raw.trim().to_lowercase();
    match clean.as_str() {
        "" | "eng" => Ok("eng".into()),
        "hin" => Ok("hin".into()),
        "eng+hin" | "hin+eng" => Ok("eng+hin".into()),
        _ => Err(format!("Unsupported OCR language '{raw}'. Use eng, hin, or eng+hin.")),
    }
}

pub fn list_ocr_languages(bin: &Path) -> Vec<String> {
    let Ok(out) = Command::new(bin).arg("--list-langs").output() else {
        return vec![];
    };
    if !out.status.success() {
        return vec![];
    }
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines()
        .skip(1)
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

pub fn ocr_status(cfg: &AppConfig) -> OcrStatus {
    let bin = find_tesseract_binary(&cfg.data_dir);
    let langs = bin.as_deref().map(list_ocr_languages).unwrap_or_default();
    OcrStatus {
        enabled: cfg.ocr.enabled,
        allow_screen_capture: cfg.ocr.allow_screen_capture,
        tesseract_found: bin.is_some(),
        tesseract_path: bin.map(|p| p.display().to_string()),
        languages: langs,
        license: "Apache-2.0 (tesseract-ocr/tesseract + tessdata_fast)".into(),
    }
}

/// Runs explicit, opt-in local OCR on an image file using fixed argv (zero shell interpolation).
pub fn extract_text_from_image(
    cfg: &AppConfig,
    image_path: &Path,
    lang_raw: &str,
    override_bin: Option<&Path>,
) -> Result<OcrResult, String> {
    if !cfg.ocr.enabled {
        return Err("OCR is disabled in settings.".into());
    }
    let lang = validate_ocr_lang(lang_raw)?;
    if !image_path.is_file() {
        return Err(format!("Image file not found: {}", image_path.display()));
    }
    let ext = image_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if !ALLOWED_IMAGE_EXTS.contains(&ext.as_str()) {
        return Err(format!(
            "Unsupported image format '.{ext}'. Supported: {}.",
            ALLOWED_IMAGE_EXTS.join(", ")
        ));
    }
    let size = std::fs::metadata(image_path).map(|m| m.len()).unwrap_or(0);
    if size == 0 || size > MAX_IMAGE_BYTES {
        return Err("Image file must be between 1 byte and 20 MiB.".into());
    }

    let bin = match override_bin {
        Some(p) if p.is_file() => p.to_path_buf(),
        Some(p) => return Err(format!("tesseract binary not found at {}", p.display())),
        None => find_tesseract_binary(&cfg.data_dir).ok_or_else(|| {
            "Tesseract OCR not installed. Install tesseract (Apache-2.0) or set JARVIS_TESSERACT_BIN."
                .to_string()
        })?,
    };

    let out = Command::new(&bin)
        .arg(image_path)
        .arg("stdout")
        .arg("-l")
        .arg(&lang)
        .arg("--quiet")
        .output()
        .map_err(|e| format!("Failed executing tesseract: {e}"))?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(format!("Tesseract OCR failed: {stderr}"));
    }

    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if text.is_empty() {
        return Err("No readable text detected in image.".into());
    }
    let untrusted_flags = scan_injection_flags(&text);
    let source_label = image_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "image".into());

    Ok(OcrResult {
        source_label,
        lang,
        text,
        untrusted_flags,
    })
}
