// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! GODO's brain: one call, `chat`, that answers a system brief and a request with the brain the
//! person chose: a model of their ChatGPT account (GPT-6-Luna, high effort, by default) or a model
//! on this PC behind an OpenAI-compatible endpoint.

pub mod chatgpt;
pub mod local;

use anyhow::{Context, Result};
use ingodaudio_contracts::{BrainProvider, BrainSettings, ChatgptAccount};
use serde_json::json;
use std::{path::PathBuf, sync::OnceLock};

/// The longest brief, request or answer the brain passes on.
pub(crate) const MAX_BYTES: u64 = 256 * 1024;

static HOME: OnceLock<PathBuf> = OnceLock::new();

/// The folder of the app's own ChatGPT sign-in. Set once when the app starts; the first value wins.
pub fn set_home(folder: PathBuf) {
    let _ = HOME.set(folder);
}

/// The sign-in folder. Never falls back to the Codex CLI's or INGODVDO's folder.
pub(crate) fn codex_home() -> Result<PathBuf> {
    let home = HOME.get().cloned().context("Connect a ChatGPT account in Settings → GODO's brain first")?;
    std::fs::create_dir_all(&home).context("Cannot create the ChatGPT sign-in folder")?;
    Ok(home)
}

/// Who is connected, for the screen.
pub fn account() -> ChatgptAccount {
    let home = HOME.get().map(|h| h.display().to_string()).unwrap_or_default();
    match chatgpt::identity() {
        Ok(Some((email, plan))) => ChatgptAccount { signed_in: true, email, plan, home },
        _ => ChatgptAccount { home, ..Default::default() },
    }
}

/// One answer from the chosen brain.
pub fn chat(settings: &BrainSettings, system: &str, request: &str) -> Result<String> {
    settings.validate().map_err(anyhow::Error::msg)?;
    match settings.provider {
        BrainProvider::Chatgpt => chatgpt::chat(
            settings,
            json!([{"role": "system", "content": system}, {"role": "user", "content": request}]),
        ),
        BrainProvider::Local => local::chat(settings, system, request),
    }
}
