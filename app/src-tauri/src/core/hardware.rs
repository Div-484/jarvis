use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;
use sysinfo::{Disks, System};

use super::config::ModelTier;

#[derive(Debug, Clone, Serialize)]
pub struct HardwareInfo {
    pub os: String,
    pub os_version: String,
    pub arch: String,
    pub cpu_brand: String,
    pub cpu_cores: usize,
    pub ram_total_gb: f64,
    pub ram_available_gb: f64,
    pub disk_total_gb: f64,
    pub disk_free_gb: f64,
    pub recommended_tier: String,
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn recommend_tier(ram_total_gb: f64, ram_available_gb: f64, tiers: &BTreeMap<String, ModelTier>) -> String {
    // Hard low-RAM guardrail: if less than ~3.5 GB free RAM right now, stay on ultra-safe Tier 0.
    if ram_available_gb < 3.5 && tiers.contains_key("tier_0") {
        return "tier_0".to_string();
    }
    let mut best_key = tiers
        .keys()
        .next()
        .cloned()
        .unwrap_or_else(|| "tier_0".to_string());
    let mut best_min = -1.0_f64;
    for (k, tier) in tiers {
        if ram_total_gb >= tier.min_total_ram_gb && tier.min_total_ram_gb >= best_min {
            best_min = tier.min_total_ram_gb;
            best_key = k.clone();
        }
    }
    best_key
}

pub fn probe_hardware(target_path: &Path, tiers: &BTreeMap<String, ModelTier>) -> HardwareInfo {
    let gib = 1024.0_f64.powi(3);

    let (ram_total_gb, ram_available_gb, cpu_brand, cpu_cores) = match System::new_all() {
        Ok(mut sys) => {
            sys.refresh_memory();
            sys.refresh_cpu_all();
            let brand = sys
                .cpus()
                .first()
                .map(|c| c.brand().trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Unknown CPU".to_string());
            let cores = sys.cpus().len().max(1);
            (
                round2(sys.total_memory() as f64 / gib),
                round2(sys.available_memory() as f64 / gib),
                brand,
                cores,
            )
        }
        Err(_) => (0.0, 0.0, "Unknown CPU".to_string(), 1),
    };

    let (disk_total_gb, disk_free_gb) = match Disks::new_with_refreshed_list() {
        Ok(disks) => {
            let best_disk = disks
                .iter()
                .filter(|d| target_path.starts_with(d.mount_point()))
                .max_by_key(|d| d.mount_point().as_os_str().len())
                .or_else(|| disks.iter().next());
            match best_disk {
                Some(d) => (
                    round2(d.total_space() as f64 / gib),
                    round2(d.available_space() as f64 / gib),
                ),
                None => (0.0, 0.0),
            }
        }
        Err(_) => (0.0, 0.0),
    };

    let recommended_tier = recommend_tier(ram_total_gb, ram_available_gb, tiers);

    HardwareInfo {
        os: System::name().unwrap_or_else(|_| std::env::consts::OS.to_string()),
        os_version: System::os_version().unwrap_or_else(|_| "unknown".to_string()),
        arch: std::env::consts::ARCH.to_string(),
        cpu_brand,
        cpu_cores,
        ram_total_gb,
        ram_available_gb,
        disk_total_gb,
        disk_free_gb,
        recommended_tier,
    }
}
