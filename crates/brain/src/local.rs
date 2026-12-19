// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! A brain on this PC: any OpenAI-compatible `/v1/chat/completions` on 127.0.0.1 (llama-swap,
//! LM Studio, llama.cpp server). Nothing leaves the PC.

use crate::MAX_BYTES;
use anyhow::{Context, Result, bail, ensure};
use ingodaudio_contracts::BrainSettings;
use serde_json::{Value, json};
use std::time::Duration;

/// Thinking models may take a while on a long chat.
const REPLY_SECONDS: u64 = 900;

pub fn chat(settings: &BrainSettings, system: &str, request: &str) -> Result<String> {
    ensure!((system.len() + request.len()) as u64 <= MAX_BYTES, "Brain request exceeds 256 KiB");
    let url = format!("{}/chat/completions", settings.local_url.trim().trim_end_matches('/'));
    let body = json!({
        "model": settings.local_model.trim(),
        "messages": [{"role": "system", "content": system}, {"role": "user", "content": request}],
        "temperature": 0.3,
        "stream": false,
    });
    let reply = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(REPLY_SECONDS))
        .build()?
        .post(&url)
        .json(&body)
        .send()
        .with_context(|| format!("The brain on this PC does not answer at {url}. Start it, or pick the ChatGPT brain."))?;
    let status = reply.status();
    if !status.is_success() {
        let detail: String = reply.text().unwrap_or_default().chars().take(300).collect();
        bail!("The brain on this PC answered {status}: {detail}");
    }
    let answer: Value = reply.json().context("Unreadable answer from the brain on this PC")?;
    text(&answer)
}

/// The answer text, without the thinking some local models put in front of it.
fn text(answer: &Value) -> Result<String> {
    let content = answer["choices"][0]["message"]["content"].as_str().unwrap_or("");
    let content = match content.rfind("</think>") {
        Some(end) => &content[end + "</think>".len()..],
        None => content,
    };
    let content = content.trim();
    ensure!(!content.is_empty(), "Empty answer from the brain on this PC");
    Ok(content.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thinking_is_dropped_and_empty_answers_are_errors() {
        let answer = json!({"choices": [{"message": {"content": "<think>hmm</think>\n{\"message\":\"hi\"}"}}]});
        assert_eq!(text(&answer).unwrap(), "{\"message\":\"hi\"}");
        assert!(text(&json!({"choices": []})).is_err());
    }
}
