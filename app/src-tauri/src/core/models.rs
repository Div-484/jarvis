use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use sysinfo::Disks;

use super::config::ModelTier;

#[derive(Debug, Clone, Serialize)]
pub struct ModelStatus {
    pub tier_id: String,
    pub model_id: String,
    pub file_name: String,
    pub installed: bool,
    pub path: Option<String>,
    pub size_bytes: u64,
    pub expected_sha256: Option<String>,
    pub actual_sha256: Option<String>,
    pub integrity: String, // "verified" | "mismatch" | "unverified" | "missing"
    pub license: String,
}

pub fn models_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("models")
}

pub fn compute_sha256(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e| format!("Failed opening {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).map_err(|e| format!("Failed reading {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

fn free_disk_bytes(target_dir: &Path) -> Option<u64> {
    let disks = Disks::new_with_refreshed_list().ok()?;
    let best = disks
        .iter()
        .filter(|d| target_dir.starts_with(d.mount_point()))
        .max_by_key(|d| d.mount_point().as_os_str().len())
        .or_else(|| disks.iter().next())?;
    Some(best.available_space())
}

fn safe_file_name(name: &str) -> Result<(), String> {
    if name.is_empty()
        || name.contains("..")
        || name.contains('/')
        || name.contains('\\')
        || name.contains('\0')
    {
        return Err(format!("Unsafe model filename '{name}'."));
    }
    Ok(())
}

pub fn check_model_status(
    data_dir: &Path,
    tier_id: &str,
    tier: &ModelTier,
    verify_hash: bool,
) -> ModelStatus {
    let mdir = models_dir(data_dir);
    let candidate = mdir.join(&tier.file_name);

    if !candidate.is_file() {
        return ModelStatus {
            tier_id: tier_id.to_string(),
            model_id: tier.model_id.clone(),
            file_name: tier.file_name.clone(),
            installed: false,
            path: None,
            size_bytes: 0,
            expected_sha256: tier.sha256.clone(),
            actual_sha256: None,
            integrity: "missing".into(),
            license: tier.license.clone(),
        };
    }

    let size_bytes = fs::metadata(&candidate).map(|m| m.len()).unwrap_or(0);
    let (actual_sha256, integrity) = if verify_hash {
        match compute_sha256(&candidate) {
            Ok(actual) => match &tier.sha256 {
                Some(expected) if actual.eq_ignore_ascii_case(expected) => {
                    (Some(actual), "verified".to_string())
                }
                Some(_) => (Some(actual), "mismatch".to_string()),
                None => (Some(actual), "unverified".to_string()),
            },
            Err(_) => (None, "mismatch".to_string()),
        }
    } else {
        match &tier.sha256 {
            Some(_) => (None, "unverified".to_string()),
            None => (None, "unverified".to_string()),
        }
    };

    ModelStatus {
        tier_id: tier_id.to_string(),
        model_id: tier.model_id.clone(),
        file_name: tier.file_name.clone(),
        installed: true,
        path: Some(candidate.display().to_string()),
        size_bytes,
        expected_sha256: tier.sha256.clone(),
        actual_sha256,
        integrity,
        license: tier.license.clone(),
    }
}

pub fn list_models(
    data_dir: &Path,
    tiers: &BTreeMap<String, ModelTier>,
    verify_hash: bool,
) -> Vec<ModelStatus> {
    tiers
        .iter()
        .map(|(id, tier)| check_model_status(data_dir, id, tier, verify_hash))
        .collect()
}

/// Imports a GGUF file from local disk/USB into `<data_dir>/models/<tier.file_name>`.
/// Verifies free disk space first, hashes during copy, rejects SHA-256 mismatches,
/// and atomically renames only after verification succeeds.
pub fn import_model_from_disk(
    source_path: &Path,
    data_dir: &Path,
    tier_id: &str,
    tier: &ModelTier,
) -> Result<ModelStatus, String> {
    safe_file_name(&tier.file_name)?;
    if !source_path.is_file() {
        return Err(format!("Source file not found: {}", source_path.display()));
    }
    let src_len = fs::metadata(source_path)
        .map_err(|e| format!("Cannot read source metadata: {e}"))?
        .len();
    if src_len == 0 {
        return Err("Source model file is empty.".into());
    }

    let mdir = models_dir(data_dir);
    fs::create_dir_all(&mdir).map_err(|e| format!("Failed creating models dir: {e}"))?;

    // Require file size + 128 MiB safety buffer before copying.
    let buffer_bytes = 128 * 1024 * 1024_u64;
    if let Some(free) = free_disk_bytes(&mdir) {
        if free < src_len.saturating_add(buffer_bytes) {
            return Err(format!(
                "Insufficient disk space: need ~{} MB free, only {} MB available.",
                (src_len + buffer_bytes) / (1024 * 1024),
                free / (1024 * 1024)
            ));
        }
    }

    let part_path = mdir.join(format!("{}.part", tier.file_name));
    let dest_path = mdir.join(&tier.file_name);

    let copy_result = (|| -> Result<String, String> {
        let mut src = File::open(source_path).map_err(|e| format!("Open source failed: {e}"))?;
        let mut dst = File::create(&part_path).map_err(|e| format!("Create temp file failed: {e}"))?;
        let mut hasher = Sha256::new();
        let mut buf = [0u8; 64 * 1024];
        loop {
            let n = src.read(&mut buf).map_err(|e| format!("Read failed: {e}"))?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
            dst.write_all(&buf[..n]).map_err(|e| format!("Write failed: {e}"))?;
        }
        dst.flush().map_err(|e| format!("Flush failed: {e}"))?;
        Ok(hex::encode(hasher.finalize()))
    })();

    let actual_hash = match copy_result {
        Ok(h) => h,
        Err(e) => {
            let _ = fs::remove_file(&part_path);
            return Err(e);
        }
    };

    if let Some(expected) = &tier.sha256 {
        if !actual_hash.eq_ignore_ascii_case(expected) {
            let _ = fs::remove_file(&part_path);
            return Err(format!(
                "SHA-256 mismatch! Expected {expected}, got {actual_hash}. Import rejected and temp file deleted."
            ));
        }
    }

    fs::rename(&part_path, &dest_path).map_err(|e| {
        let _ = fs::remove_file(&part_path);
        format!("Failed finalizing imported model: {e}")
    })?;

    Ok(ModelStatus {
        tier_id: tier_id.to_string(),
        model_id: tier.model_id.clone(),
        file_name: tier.file_name.clone(),
        installed: true,
        path: Some(dest_path.display().to_string()),
        size_bytes: src_len,
        expected_sha256: tier.sha256.clone(),
        actual_sha256: Some(actual_hash),
        integrity: if tier.sha256.is_some() {
            "verified".to_string()
        } else {
            "unverified".to_string()
        },
        license: tier.license.clone(),
    })
}

pub fn delete_installed_model(data_dir: &Path, tier: &ModelTier) -> Result<bool, String> {
    safe_file_name(&tier.file_name)?;
    let mdir = models_dir(data_dir);
    let target = mdir.join(&tier.file_name);
    if !target.exists() {
        return Ok(false);
    }
    let canon_dir = mdir.canonicalize().map_err(|e| e.to_string())?;
    let canon_target = target.canonicalize().map_err(|e| e.to_string())?;
    if !canon_target.starts_with(&canon_dir) {
        return Err("Refusing to delete file outside models directory.".into());
    }
    fs::remove_file(&canon_target).map_err(|e| format!("Failed deleting model: {e}"))?;
    Ok(true)
}

pub fn find_llama_server_binary(data_dir: &Path) -> Option<PathBuf> {
    let exe_name = if cfg!(windows) {
        "llama-server.exe"
    } else {
        "llama-server"
    };

    // 1. App data bin/ directory
    let local_bin = data_dir.join("bin").join(exe_name);
    if local_bin.is_file() {
        return Some(local_bin);
    }

    // 2. Explicit env var override
    if let Ok(custom) = std::env::var("JARVIS_LLAMA_SERVER_BIN") {
        let p = PathBuf::from(custom);
        if p.is_file() {
            return Some(p);
        }
    }

    // 3. System PATH lookup
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join(exe_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}
