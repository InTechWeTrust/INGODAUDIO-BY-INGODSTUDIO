// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! audio.cpp (ShugoAI, Apache-2.0): every GGUF model of the app runs on one build of it, the
//! Windows Vulkan portable build, which runs on the CPU and on NVIDIA, AMD or Intel GPUs. It lives
//! in `<Models>\Runtime\audio.cpp` (or the folder set in Settings) and is installed from audio.cpp's
//! GitHub release.

use crate::models::download;
use anyhow::{Context, Result, bail, ensure};
use ingodaudio_contracts::{Device, Hardware, Settings};
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

pub const CLI: &str = "audiocpp_cli.exe";
pub const SERVER: &str = "audiocpp_server.exe";
pub const ZIP: &str = "audio-v0.9.8-mr3-acemusic-bin-windows-x64-vulkan-portable.zip";
pub const ZIP_BYTES: u64 = 58_397_746;
pub const ZIP_SHA: &str = "654ca7de4f4b1ba484f3ec2a097971f419c1174ae7cbe361c56f0dc9b3b4d17f";

pub fn url() -> String {
    format!("https://github.com/0xShug0/audio.cpp/releases/download/{}/{ZIP}", crate::catalog::AUDIOCPP_TAG)
}

/// The installed runtime folder (the one holding `audiocpp_cli.exe`).
pub fn locate(settings: &Settings) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    let set = settings.audiocpp_dir.trim();
    if !set.is_empty() {
        let set = PathBuf::from(set);
        candidates.extend([set.clone(), set.join("vulkan"), set.join("cpu")]);
    }
    candidates.push(default_dir(settings));
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.extend([dir.join("runtime").join("audiocpp").join("vulkan"), dir.join("runtime").join("audiocpp")]);
    }
    candidates.into_iter().find(|dir| dir.join(CLI).is_file())
}

pub fn default_dir(settings: &Settings) -> PathBuf {
    PathBuf::from(&settings.models_root).join("Runtime").join("audio.cpp")
}

pub fn require(settings: &Settings) -> Result<PathBuf> {
    locate(settings).context("ยังไม่ได้ติดตั้ง audio.cpp — กดติดตั้งที่หน้า ⚙ โมเดล / audio.cpp is not installed (Settings → Models)")
}

/// Download and unpack the runtime into `<Models>\Runtime\audio.cpp`.
pub fn install(settings: &Settings, progress: &mut dyn FnMut(u64, u64)) -> Result<PathBuf> {
    let target = default_dir(settings);
    std::fs::create_dir_all(&target)?;
    let zip_path = target.join(ZIP);
    download(&url(), &zip_path, ZIP_BYTES, ZIP_SHA, progress)?;
    let mut archive = zip::ZipArchive::new(std::fs::File::open(&zip_path)?)?;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let Some(relative) = entry.enclosed_name() else { bail!("unsafe path in {ZIP}") };
        let out = target.join(relative);
        if entry.is_dir() {
            std::fs::create_dir_all(&out)?;
        } else {
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::io::copy(&mut entry, &mut std::fs::File::create(&out)?)?;
        }
    }
    let _ = std::fs::remove_file(&zip_path);
    ensure!(target.join(CLI).is_file(), "{ZIP} has no {CLI}");
    Ok(target)
}

/// CPU or a GPU for a model that needs `min_vram_gb` on the GPU. Auto picks the GPU only when the
/// biggest card has the room (and never for models that are quick on the CPU anyway).
pub fn backend(settings: &Settings, hardware: &Hardware, min_vram_gb: f32, cpu_is_quick: bool) -> Backend {
    let best = hardware.gpus.iter().enumerate().max_by(|a, b| a.1.vram_gb.total_cmp(&b.1.vram_gb));
    let gpu = best.filter(|(_, g)| g.vram_gb + 0.5 >= min_vram_gb).map(|(i, g)| Backend::Gpu { index: i, name: g.name.clone() });
    match settings.device {
        Device::Cpu => Backend::Cpu,
        Device::Gpu => gpu.unwrap_or(Backend::Cpu),
        Device::Auto if cpu_is_quick => Backend::Cpu,
        Device::Auto => gpu.unwrap_or(Backend::Cpu),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Backend {
    Cpu,
    Gpu { index: usize, name: String },
}

impl Backend {
    pub fn args(&self) -> Vec<String> {
        match self {
            Self::Cpu => vec!["--backend".into(), "cpu".into()],
            Self::Gpu { name, .. } => vec!["--backend".into(), "vulkan".into(), "--device-name".into(), name.clone()],
        }
    }

    pub fn label(&self) -> String {
        match self {
            Self::Cpu => "CPU".into(),
            Self::Gpu { name, .. } => format!("GPU {name}"),
        }
    }
}

/// One run of `audiocpp_cli` with a log file; the last log line is in the error when it fails.
/// `stdout`, when given, receives what the CLI prints (the text of ASR results).
pub fn run_cli(
    runtime: &Path,
    args: &[String],
    log: &Path,
    stdout: Option<&Path>,
    timeout: Duration,
    cancelled: &mut dyn FnMut() -> bool,
) -> Result<()> {
    let mut command = Command::new(runtime.join(CLI));
    command
        .args(args)
        .arg("--log-file")
        .arg(log)
        .current_dir(runtime)
        .stdin(Stdio::null())
        .stderr(std::fs::File::create(log.with_extension("stderr.txt"))?);
    match stdout {
        Some(path) => command.stdout(std::fs::File::create(path)?),
        None => command.stdout(Stdio::null()),
    };
    let status = ingod_process::run(&mut command, timeout, || Ok(cancelled()))?;
    if !status.success() {
        let stderr = ingod_process::read_text(&log.with_extension("stderr.txt"), 1 << 20).unwrap_or_default();
        let reason = stderr.lines().rev().find(|l| l.contains("failed") || l.contains("error")).map(str::to_string);
        bail!("audio.cpp: {}", reason.unwrap_or_else(|| last_line(log)));
    }
    Ok(())
}

pub fn last_line(log: &Path) -> String {
    ingod_process::read_text(log, 4 << 20)
        .unwrap_or_default()
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .unwrap_or_default()
        .chars()
        .take(300)
        .collect()
}

/// A model held in `audiocpp_server` on a free local port while a batch of requests runs; it
/// stops when dropped.
pub struct Server {
    _service: ingod_process::Service,
    pub base: String,
    pub log: PathBuf,
}

impl Server {
    pub fn start(executable: &Path, model: &Path, args: &[String], log: &Path, startup: Duration) -> Result<Self> {
        let port = std::net::TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
        let mut command = Command::new(executable);
        command
            .args(["--no-ui", "--host", "127.0.0.1", "--port", &port.to_string()])
            .arg("--model")
            .arg(model)
            .args(args)
            .arg("--log-file")
            .arg(log)
            .current_dir(executable.parent().context("runtime folder")?)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let mut service = ingod_process::Service::spawn(&mut command)?;
        let base = format!("http://127.0.0.1:{port}");
        let client = reqwest::blocking::Client::new();
        let started = Instant::now();
        loop {
            ensure!(service.running(), "audio.cpp server stopped while loading: {}", last_line(log));
            if client.get(format!("{base}/health")).timeout(Duration::from_secs(2)).send().is_ok_and(|r| r.status().is_success()) {
                return Ok(Self { _service: service, base, log: log.to_path_buf() });
            }
            ensure!(started.elapsed() < startup, "audio.cpp server did not start in {} s", startup.as_secs());
            std::thread::sleep(Duration::from_millis(250));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ingodaudio_contracts::Gpu;

    #[test]
    fn auto_uses_the_gpu_only_when_it_fits_and_helps() {
        let mut settings = Settings::default();
        let hw = Hardware { gpus: vec![Gpu { name: "RTX".into(), vendor: "NVIDIA".into(), vram_gb: 8.0 }], ..Default::default() };
        assert_eq!(backend(&settings, &hw, 4.0, false), Backend::Gpu { index: 0, name: "RTX".into() });
        assert_eq!(backend(&settings, &hw, 12.0, false), Backend::Cpu);
        assert_eq!(backend(&settings, &hw, 3.0, true), Backend::Cpu);
        settings.device = Device::Gpu;
        assert_eq!(backend(&settings, &hw, 3.0, true), Backend::Gpu { index: 0, name: "RTX".into() });
        settings.device = Device::Cpu;
        assert_eq!(backend(&settings, &hw, 1.0, false), Backend::Cpu);
    }
}
