// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! Settings live in one JSON file: `%APPDATA%\INGODAUDIO\settings.json`, or the file named by
//! `INGODAUDIO_SETTINGS`. Unset folders default to `Documents\INGODAUDIO\{Models,Library}`; a
//! Models folder shared with INGODVDO can be chosen instead.

use anyhow::{Context, Result};
use ingodaudio_contracts::Settings;
use std::path::{Path, PathBuf};

pub fn default_file() -> PathBuf {
    if let Some(file) = std::env::var_os("INGODAUDIO_SETTINGS") {
        return PathBuf::from(file);
    }
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| home().join(".config"));
    base.join("INGODAUDIO").join("settings.json")
}

/// The app's own folder, `%APPDATA%\INGODAUDIO`, whatever settings file is in use.
pub fn app_dir() -> PathBuf {
    std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| home().join(".config")).join("INGODAUDIO")
}

fn home() -> PathBuf {
    std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

fn documents() -> PathBuf {
    home().join("Documents").join("INGODAUDIO")
}

pub fn load(file: &Path) -> Result<Settings> {
    let mut settings: Settings = if file.is_file() {
        serde_json::from_str(&std::fs::read_to_string(file)?).with_context(|| format!("read {}", file.display()))?
    } else {
        Settings::default()
    };
    if settings.models_root.trim().is_empty() {
        settings.models_root = std::env::var("INGODAUDIO_MODELS").unwrap_or_else(|_| documents().join("Models").display().to_string());
    }
    if settings.library_root.trim().is_empty() {
        settings.library_root = std::env::var("INGODAUDIO_LIBRARY").unwrap_or_else(|_| documents().join("Library").display().to_string());
    }
    if settings.language.is_empty() {
        settings.language = "th".into();
    }
    Ok(settings)
}

pub fn save(file: &Path, settings: &Settings) -> Result<()> {
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    ingodaudio_library::write_json(file, settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_gives_defaults_and_saves() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("s.json");
        let mut settings = load(&file).unwrap();
        assert!(!settings.models_root.is_empty() && !settings.library_root.is_empty());
        settings.threads = 6;
        save(&file, &settings).unwrap();
        assert_eq!(load(&file).unwrap().threads, 6);
    }
}
