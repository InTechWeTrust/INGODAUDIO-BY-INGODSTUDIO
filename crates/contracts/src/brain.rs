// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! GODO's brain: a model of the person's ChatGPT account (GPT-6-Luna, high effort, by default)
//! or a model on this PC behind an OpenAI-compatible endpoint (llama-swap, LM Studio, llama.cpp).
//! The same shape as INGODVDO's brain, so both apps read the same choices.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BrainProvider {
    /// A model of the connected ChatGPT account (device sign-in, no CLI).
    #[default]
    Chatgpt,
    /// A model on this PC behind an OpenAI-compatible `/v1/chat/completions`.
    Local,
}

pub const DEFAULT_GPT: &str = "gpt-6-luna";
pub const DEFAULT_LOCAL_URL: &str = "http://127.0.0.1:1234/v1";
pub const DEFAULT_LOCAL_MODEL: &str = "qwen4-35b-a3b@basalt";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BrainSettings {
    pub provider: BrainProvider,
    /// A model of the ChatGPT account as its catalog names it (`gpt-6-luna` …).
    pub model: String,
    pub effort: Effort,
    /// Base URL of the local OpenAI-compatible server (127.0.0.1 only).
    pub local_url: String,
    pub local_model: String,
}

impl Default for BrainSettings {
    fn default() -> Self {
        Self {
            provider: BrainProvider::Chatgpt,
            model: DEFAULT_GPT.into(),
            effort: Effort::High,
            local_url: DEFAULT_LOCAL_URL.into(),
            local_model: DEFAULT_LOCAL_MODEL.into(),
        }
    }
}

/// A model id as the ChatGPT catalog names it: lowercase letters, digits, `.`, `-` and `_`, at most 64.
pub fn valid_model_id(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'_'))
        && id.bytes().next().is_some_and(|b| b.is_ascii_alphanumeric())
}

impl BrainSettings {
    pub fn validate(&self) -> Result<(), String> {
        if self.provider == BrainProvider::Chatgpt && !valid_model_id(self.model.trim()) {
            return Err(format!("Unknown GPT model name: {}", self.model));
        }
        if self.provider == BrainProvider::Local {
            let url = self.local_url.trim();
            let local = ["http://127.0.0.1:", "http://localhost:", "http://[::1]:"].iter().any(|p| url.starts_with(p));
            if !local {
                return Err("The local brain must be on this PC (http://127.0.0.1:port/v1)".into());
            }
            if self.local_model.trim().is_empty() || self.local_model.chars().any(char::is_control) {
                return Err("Name the local model".into());
            }
        }
        Ok(())
    }

    /// The brain as people read it.
    pub fn title(&self) -> String {
        match self.provider {
            BrainProvider::Chatgpt => format!("{} · {}", self.model, self.effort.as_str()),
            BrainProvider::Local => format!("{} (this PC)", self.local_model),
        }
    }
}

/// One model the signed-in ChatGPT account may use, from its live catalog.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountModel {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub efforts: Vec<Effort>,
    pub default_effort: Effort,
}

/// What the app knows about the ChatGPT connection, without any token.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatgptAccount {
    pub signed_in: bool,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub plan: String,
    /// The folder of the app's own sign-in (apart from the Codex CLI's and INGODVDO's).
    pub home: String,
}

/// The one-time code for a device sign-in: open `url`, sign in, enter `code`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceCode {
    pub url: String,
    pub code: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Effort {
    Minimal,
    Low,
    #[default]
    Medium,
    High,
    XHigh,
    Max,
}

impl Effort {
    pub const ALL: [Self; 6] = [Self::Minimal, Self::Low, Self::Medium, Self::High, Self::XHigh, Self::Max];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Minimal => "minimal",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::XHigh => "xhigh",
            Self::Max => "max",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|e| e.as_str() == name.trim().to_ascii_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_brain_is_gpt_6_luna_high() {
        let brain = BrainSettings::default();
        assert_eq!((brain.provider, brain.model.as_str(), brain.effort), (BrainProvider::Chatgpt, "gpt-6-luna", Effort::High));
        assert!(brain.validate().is_ok());
        // An old settings file without a brain reads as the default.
        let read: BrainSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(read, brain);
    }

    #[test]
    fn efforts_roundtrip_and_bad_brains_are_refused() {
        for effort in Effort::ALL {
            assert_eq!(Effort::parse(effort.as_str()), Some(effort));
            assert_eq!(serde_json::to_value(effort).unwrap(), effort.as_str());
        }
        let mut brain = BrainSettings { model: "GPT 6 Luna".into(), ..Default::default() };
        assert!(brain.validate().is_err());
        brain = BrainSettings { provider: BrainProvider::Local, local_url: "https://example.com/v1".into(), ..Default::default() };
        assert!(brain.validate().is_err());
        brain.local_url = DEFAULT_LOCAL_URL.into();
        assert!(brain.validate().is_ok());
    }
}
