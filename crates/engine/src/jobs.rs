// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! Every job of the app. A job gets the engine, says how it is going, can be cancelled, and
//! returns the files it made (all of them in the library or next to it).

mod analyze;
mod music;
mod separate;
mod transcribe;
mod voice;

pub use analyze::analyze;
pub use transcribe::transcribe;

use crate::Engine;
use anyhow::{Result, bail};
use ingodaudio_contracts::{Hardware, JobRequest};
use std::path::PathBuf;

/// What a job may use while it runs.
pub struct Ctx<'a> {
    pub engine: &'a Engine,
    pub hardware: &'a Hardware,
    pub progress: &'a mut dyn FnMut(&str),
    pub cancelled: &'a dyn Fn() -> bool,
}

impl Ctx<'_> {
    pub fn say(&mut self, message: &str) {
        (self.progress)(message);
    }

    pub fn check(&self) -> Result<()> {
        if (self.cancelled)() {
            bail!("ยกเลิกแล้ว / cancelled");
        }
        Ok(())
    }
}

pub fn run(request: &JobRequest, ctx: &mut Ctx) -> Result<Vec<PathBuf>> {
    match request {
        JobRequest::Transcribe { file, language, speakers, script, out_dir } => {
            transcribe(ctx, file.as_ref(), language, *speakers, script, out_dir)
        }
        JobRequest::Analyze { file } => analyze(ctx, file.as_ref(), true).map(|(files, _)| files),
        JobRequest::DesignVoice { character, label, description, sample_text, seed } => {
            voice::design(ctx, character, label, description, sample_text, *seed)
        }
        JobRequest::CloneVoice { character, label, file, ref_text, consent_owner } => {
            voice::clone(ctx, character, label, file.as_ref(), ref_text, consent_owner)
        }
        JobRequest::Speak { character, voice, lines, engine } => voice::speak(ctx, character, voice.as_deref(), lines, engine),
        JobRequest::Music { prompt, lyrics, duration_s, model, bgm, seed, title } => {
            music::music(ctx, prompt, lyrics, *duration_s, model, *bgm, *seed, title)
        }
        JobRequest::Sfx { prompt, duration_s, model, takes, seed, title } => music::sfx(ctx, prompt, *duration_s, model, *takes, *seed, title),
        JobRequest::Separate { file } => separate::separate(ctx, file.as_ref()),
    }
}

/// A file's name without its extension, safe as a folder name.
pub(crate) fn stem(file: &std::path::Path) -> String {
    ingodaudio_library::safe(&file.file_stem().unwrap_or_default().to_string_lossy())
}

/// Letters that carry sound, lower case, for comparing what was asked with what was heard.
pub(crate) fn letters(text: &str) -> Vec<char> {
    text.chars().filter(|c| c.is_alphanumeric() && !('\u{0E46}'..='\u{0E4E}').contains(c) && *c != '\u{0E31}').flat_map(char::to_lowercase).collect()
}

/// 1 − edit distance / length: 1.0 when the letters are the same.
pub(crate) fn similarity(a: &str, b: &str) -> f32 {
    let (a, b) = (letters(a), letters(b));
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut current = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            current[j + 1] = (previous[j] + usize::from(ca != cb)).min(previous[j + 1] + 1).min(current[j] + 1);
        }
        previous = current;
    }
    1.0 - previous[b.len()] as f32 / a.len().max(b.len()) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn similarity_ignores_spaces_tone_marks_and_case() {
        assert!((similarity("Hello, world", "hello world") - 1.0).abs() < 1e-6);
        assert!(similarity("สวัสดีครับ", "สวัสดี ครับ") > 0.99);
        assert!(similarity("สวัสดีครับ", "ลาก่อน") < 0.3);
    }
}
