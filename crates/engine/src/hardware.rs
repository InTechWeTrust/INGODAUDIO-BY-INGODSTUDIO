// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! The machine: CPU, RAM and GPUs, from audio.cpp's own device list (`--list-devices --json`),
//! which sees NVIDIA, AMD and Intel cards through Vulkan. Without the runtime, NVIDIA cards are
//! read from `nvidia-smi` and the CPU from Windows.

use crate::audiocpp;
use ingodaudio_contracts::{Gpu, Hardware, Settings, Tier};
use serde_json::Value;
use std::process::Command;

pub fn detect(settings: &Settings) -> Hardware {
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut hardware = Hardware { cpu: std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_default(), cores, ..Default::default() };
    let listed = audiocpp::locate(settings).and_then(|dir| devices(&dir.join(audiocpp::CLI)));
    if let Some(list) = listed {
        for device in list["devices"].as_array().into_iter().flatten() {
            let bytes = device["memory"]["total_bytes"].as_f64().unwrap_or(0.0);
            match device["type"].as_str() {
                Some("cpu") => {
                    hardware.cpu = device["description"].as_str().unwrap_or_default().to_string();
                    hardware.ram_gb = (bytes / 1e9) as f32;
                }
                Some("gpu") => hardware.gpus.push(Gpu {
                    name: device["description"].as_str().unwrap_or_default().to_string(),
                    vendor: vendor(device["description"].as_str().unwrap_or_default()),
                    vram_gb: (bytes / 1e9) as f32,
                }),
                _ => {}
            }
        }
    }
    if hardware.gpus.is_empty() {
        hardware.gpus = nvidia_smi();
    }
    if hardware.ram_gb == 0.0 {
        hardware.ram_gb = ram_gb();
    }
    let best = hardware.gpus.iter().map(|g| g.vram_gb).fold(0.0, f32::max);
    hardware.tier = Tier::of(best);
    hardware
}

fn vendor(name: &str) -> String {
    let lower = name.to_lowercase();
    if lower.contains("nvidia") || lower.contains("geforce") || lower.contains("rtx") {
        "NVIDIA".into()
    } else if lower.contains("amd") || lower.contains("radeon") {
        "AMD".into()
    } else if lower.contains("intel") {
        "Intel".into()
    } else {
        String::new()
    }
}

fn devices(cli: &std::path::Path) -> Option<Value> {
    let mut command = Command::new(cli);
    command.args(["--list-devices", "--json"]);
    let out = ingod_process::capture(&mut command, std::time::Duration::from_secs(30), 1 << 20).ok()?;
    let text = String::from_utf8_lossy(&out);
    let start = text.find("{\"schema_version\"")?;
    serde_json::from_str(text[start..].lines().next()?).ok()
}

fn nvidia_smi() -> Vec<Gpu> {
    let mut command = Command::new("nvidia-smi");
    command.args(["--query-gpu=name,memory.total", "--format=csv,noheader,nounits"]);
    let Ok(out) = ingod_process::capture(&mut command, std::time::Duration::from_secs(10), 1 << 16) else { return Vec::new() };
    String::from_utf8_lossy(&out)
        .lines()
        .filter_map(|line| {
            let (name, mib) = line.split_once(',')?;
            Some(Gpu { name: name.trim().into(), vendor: "NVIDIA".into(), vram_gb: mib.trim().parse::<f32>().ok()? / 1024.0 })
        })
        .collect()
}

#[cfg(windows)]
fn ram_gb() -> f32 {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    // SAFETY: the struct is zeroed and its length set, as the API asks.
    if unsafe { GlobalMemoryStatusEx(&mut status) } != 0 { status.ullTotalPhys as f32 / 1e9 } else { 0.0 }
}

#[cfg(not(windows))]
fn ram_gb() -> f32 {
    0.0
}
