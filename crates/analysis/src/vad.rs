// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! Where people speak: Silero VAD v5 (Silero Team, MIT) on ONNX Runtime. 16 kHz, windows of 512
//! samples with the 64 samples before each window in front, as the model's own runner feeds it, then
//! the same thresholds and padding as its `get_speech_timestamps`.

use anyhow::{Context, Result};
use ingodaudio_contracts::Span;
use ort::{session::Session, value::Tensor};
use std::path::Path;

pub const FILE: &str = "silero_vad.onnx";
pub const RATE: u32 = 16_000;
const WINDOW: usize = 512;
const CONTEXT: usize = 64;

/// Speech detection settings (Silero's defaults).
#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub threshold: f32,
    pub min_speech_ms: u64,
    pub min_silence_ms: u64,
    pub pad_ms: u64,
}

impl Default for Options {
    fn default() -> Self {
        Self { threshold: 0.5, min_speech_ms: 250, min_silence_ms: 100, pad_ms: 30 }
    }
}

pub struct Vad {
    session: Session,
}

impl Vad {
    pub fn load(file: &Path) -> Result<Self> {
        Ok(Self { session: ingod_onnx::session(file, 1).context("load Silero VAD")? })
    }

    /// Speech probability of every 32 ms window of 16 kHz mono sound.
    pub fn probabilities(&mut self, audio: &[f32]) -> Result<Vec<f32>> {
        let mut state = vec![0.0_f32; 2 * 128];
        let mut context = vec![0.0_f32; CONTEXT];
        let mut out = Vec::with_capacity(audio.len() / WINDOW + 1);
        for chunk in audio.chunks(WINDOW) {
            let mut input = Vec::with_capacity(CONTEXT + WINDOW);
            input.extend_from_slice(&context);
            input.extend_from_slice(chunk);
            input.resize(CONTEXT + WINDOW, 0.0);
            context.copy_from_slice(&input[input.len() - CONTEXT..]);
            let outputs = self.session.run(ort::inputs![
                "input" => Tensor::from_array(([1_usize, CONTEXT + WINDOW], input))?,
                "state" => Tensor::from_array(([2_usize, 1, 128], state.clone()))?,
                "sr" => Tensor::from_array(((), vec![i64::from(RATE)]))?,
            ])?;
            let (_, probability) = outputs["output"].try_extract_tensor::<f32>()?;
            out.push(probability[0]);
            let (_, next) = outputs["stateN"].try_extract_tensor::<f32>()?;
            state.copy_from_slice(next);
        }
        Ok(out)
    }

    /// Spans of speech in 16 kHz mono sound.
    pub fn speech(&mut self, audio: &[f32], options: Options) -> Result<Vec<Span>> {
        let probabilities = self.probabilities(audio)?;
        Ok(spans(&probabilities, audio.len(), options))
    }
}

/// Silero's `get_speech_timestamps` on window probabilities.
pub fn spans(probabilities: &[f32], samples: usize, options: Options) -> Vec<Span> {
    let window_ms = WINDOW as f64 * 1000.0 / f64::from(RATE);
    let at = |index: usize| (index as f64 * window_ms).round() as u64;
    let total = crate::ms(samples, RATE);
    let negative = (options.threshold - 0.15).max(0.01);
    let mut found: Vec<Span> = Vec::new();
    let mut start: Option<u64> = None;
    let mut silence_from: Option<u64> = None;
    for (index, &p) in probabilities.iter().enumerate() {
        let now = at(index);
        if p >= options.threshold {
            silence_from = None;
            if start.is_none() {
                start = Some(now);
            }
        } else if p < negative
            && let Some(began) = start
        {
            let quiet = *silence_from.get_or_insert(now);
            if now - quiet >= options.min_silence_ms {
                if quiet - began >= options.min_speech_ms {
                    found.push(Span { start_ms: began, end_ms: quiet });
                }
                start = None;
                silence_from = None;
            }
        }
    }
    if let Some(began) = start
        && total.saturating_sub(began) >= options.min_speech_ms
    {
        found.push(Span { start_ms: began, end_ms: total });
    }
    // Pad each span, and join spans the padding makes touch.
    let mut padded: Vec<Span> = Vec::with_capacity(found.len());
    for span in found {
        let span = Span {
            start_ms: span.start_ms.saturating_sub(options.pad_ms),
            end_ms: (span.end_ms + options.pad_ms).min(total),
        };
        match padded.last_mut() {
            Some(last) if span.start_ms <= last.end_ms => last.end_ms = last.end_ms.max(span.end_ms),
            _ => padded.push(span),
        }
    }
    padded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_follow_probabilities() {
        // 1 s quiet, 1 s speech, 1 s quiet at 32 ms windows.
        let mut p = vec![0.01; 31];
        p.extend(vec![0.9; 31]);
        p.extend(vec![0.01; 31]);
        let found = spans(&p, 3 * 16_000, Options::default());
        assert_eq!(found.len(), 1);
        assert!((found[0].start_ms as i64 - 962).abs() < 40, "{:?}", found);
        assert!((found[0].end_ms as i64 - 2014).abs() < 40, "{:?}", found);
    }

    #[test]
    fn short_blips_are_not_speech() {
        let mut p = vec![0.01; 31];
        p.extend(vec![0.9; 3]);
        p.extend(vec![0.01; 31]);
        assert!(spans(&p, 65 * 512, Options::default()).is_empty());
    }
}
