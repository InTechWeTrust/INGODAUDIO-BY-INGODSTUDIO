// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! INGODAUDIO's work, shared by the window and the CLI:
//! - [`settings`]: folders and choices, one JSON file
//! - [`catalog`] and [`models`]: which model does which job, where its files are, install and check
//! - [`hardware`]: CPU, RAM and GPUs, through audio.cpp's own device list
//! - [`audiocpp`]: the one audio.cpp build (Vulkan portable: CPU and any GPU) every GGUF model runs on
//! - [`jobs`]: transcribe, analyze, voices, music, effects, stems
//! - [`queue`]: one job at a time per machine (one model loaded), jobs of the same model together
//! - [`agent`]: GODO, the in-app agent, working the library and the queue for the person

pub mod agent;
pub mod audiocpp;
pub mod catalog;
pub mod hardware;
pub mod jobs;
pub mod models;
pub mod queue;
pub mod settings;
pub mod subtitle;
pub mod words;

use anyhow::{Context, Result};
use ingodaudio_contracts::Settings;
use ingodaudio_library::Library;
use std::path::{Path, PathBuf};

/// The settings and the folders every job needs.
#[derive(Clone)]
pub struct Engine {
    pub settings: Settings,
    pub settings_file: PathBuf,
}

impl Engine {
    /// Load the settings from `file` (or the default place), with defaults for anything unset.
    pub fn load(file: Option<&Path>) -> Result<Self> {
        let settings_file = file.map(Path::to_path_buf).unwrap_or_else(settings::default_file);
        let settings = settings::load(&settings_file)?;
        Ok(Self { settings, settings_file })
    }

    pub fn save(&self) -> Result<()> {
        settings::save(&self.settings_file, &self.settings)
    }

    pub fn models_root(&self) -> PathBuf {
        PathBuf::from(&self.settings.models_root)
    }

    pub fn library(&self) -> Result<Library> {
        ingodaudio_library::check_root(Path::new(&self.settings.library_root))?;
        Library::open(Path::new(&self.settings.library_root))
    }

    pub fn ffmpeg(&self) -> PathBuf {
        let set = self.settings.ffmpeg.trim();
        if set.is_empty() { PathBuf::from("ffmpeg") } else { PathBuf::from(set) }
    }

    /// CPU threads for one model.
    pub fn threads(&self) -> usize {
        if self.settings.threads > 0 { self.settings.threads } else { ingod_onnx::threads(8) }
    }

    /// A model file on disk (the first file of the catalog entry when `index` is 0).
    pub fn model_file(&self, id: &str, index: usize) -> Result<PathBuf> {
        let model = catalog::get(id).with_context(|| format!("unknown model {id}"))?;
        let file = model.files.get(index).with_context(|| format!("{id} has no file {index}"))?;
        let path = self.models_root().join(&file.path);
        anyhow::ensure!(
            path.is_file(),
            "ยังไม่มีโมเดล {} — ติดตั้งที่หน้า ⚙ โมเดล / model {} is not installed: {}",
            model.name,
            model.name,
            path.display()
        );
        Ok(path)
    }

    /// Where a job's scratch files go; removed when the job ends.
    pub fn scratch(&self, name: &str) -> Result<PathBuf> {
        let dir = std::env::temp_dir().join("ingodaudio").join(format!("{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        Ok(dir)
    }
}
