// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! Who speaks: CAM++ (3D-Speaker, Alibaba, Apache-2.0; the `zh_en_16k-common_advanced` model as
//! published for sherpa-onnx) turns 16 kHz speech into a 192-number voice print. One model does
//! both jobs: it splits a recording into speakers, and it says which library character a voice
//! sounds like (and whether a cloned line still sounds like its master).
//!
//! Features follow the model's metadata: Kaldi fbank 80 with samples in −1…1, minus the mean of
//! each bin over the clip (`global-mean`).

use crate::fbank::Fbank;
use anyhow::{Context, Result, ensure};
use ingodaudio_contracts::{Span, SpeakerTurn};
use ort::{session::Session, value::Tensor};
use std::path::Path;

pub const FILE: &str = "3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx";
pub const RATE: u32 = 16_000;
/// Two pieces closer than this are the same speaker (cosine). A starting value: tune it on real
/// recordings (the 18 Dec 2026 test used designed voices only).
pub const SAME_SPEAKER: f32 = 0.5;
/// A speaker is named after a character when its print is at least this close to the master.
pub const MATCH: f32 = 0.5;

pub struct Speaker {
    session: Session,
    fbank: Fbank,
}

/// A character's voice print, to match speakers against.
pub struct Known {
    pub character: String,
    pub print: Vec<f32>,
}

impl Speaker {
    pub fn load(file: &Path, threads: usize) -> Result<Self> {
        Ok(Self { session: ingod_onnx::session(file, threads).context("load CAM++")?, fbank: Fbank::new(RATE, 80) })
    }

    /// The unit-length voice print of 16 kHz mono speech (at least 0.3 s of it).
    pub fn print(&mut self, audio: &[f32]) -> Result<Vec<f32>> {
        ensure!(audio.len() >= RATE as usize * 3 / 10, "เสียงสั้นเกินไป / too little speech for a voice print");
        let (mut features, frames) = self.fbank.compute(audio);
        for bin in 0..80 {
            let mean = (0..frames).map(|f| features[f * 80 + bin]).sum::<f32>() / frames as f32;
            (0..frames).for_each(|f| features[f * 80 + bin] -= mean);
        }
        let outputs = self.session.run(ort::inputs!["x" => Tensor::from_array(([1_usize, frames, 80], features))?])?;
        let (_, print) = outputs[0].try_extract_tensor::<f32>()?;
        Ok(unit(print.to_vec()))
    }

    /// Speakers of 16 kHz mono sound, within the given speech spans: prints of 1.5 s windows every
    /// 0.75 s, joined greedily into speakers by cosine, neighbours of one speaker merged, then each
    /// speaker named after the closest known character over [`MATCH`].
    pub fn diarize(&mut self, audio: &[f32], speech: &[Span], known: &[Known]) -> Result<Vec<SpeakerTurn>> {
        let at = |ms: u64| ((ms as f64 * f64::from(RATE) / 1000.0) as usize).min(audio.len());
        let (window, step) = (1500_u64, 750_u64);
        let mut pieces: Vec<(Span, Vec<f32>)> = Vec::new();
        for span in speech {
            let length = span.end_ms - span.start_ms;
            if length < 400 {
                continue;
            }
            let mut start = span.start_ms;
            loop {
                let end = (start + window).min(span.end_ms);
                let piece = &audio[at(start)..at(end)];
                if piece.len() >= RATE as usize * 3 / 10 {
                    pieces.push((Span { start_ms: start, end_ms: end }, self.print(piece)?));
                }
                if end >= span.end_ms {
                    break;
                }
                start += step;
                if span.end_ms - start < 500 {
                    // The tail joins the last window.
                    if let Some(last) = pieces.last_mut() {
                        last.0.end_ms = span.end_ms;
                    }
                    break;
                }
            }
        }
        let labels = cluster(&pieces.iter().map(|(_, print)| print.clone()).collect::<Vec<_>>(), SAME_SPEAKER);
        // Average print per speaker, for naming.
        let count = labels.iter().copied().max().map_or(0, |m| m + 1);
        let mut centroids = vec![vec![0.0_f32; 192]; count];
        for ((_, print), &label) in pieces.iter().zip(&labels) {
            centroids[label].iter_mut().zip(print).for_each(|(c, v)| *c += v);
        }
        let names: Vec<(Option<String>, f32)> = centroids
            .into_iter()
            .map(|centroid| {
                let centroid = unit(centroid);
                known
                    .iter()
                    .map(|k| (k.character.clone(), cosine(&centroid, &k.print)))
                    .max_by(|a, b| a.1.total_cmp(&b.1))
                    .filter(|(_, score)| *score >= MATCH)
                    .map_or((None, 0.0), |(name, score)| (Some(name), score))
            })
            .collect();
        // Speakers are numbered in order of first appearance.
        let mut order: Vec<usize> = Vec::new();
        for &label in &labels {
            if !order.contains(&label) {
                order.push(label);
            }
        }
        let mut turns: Vec<SpeakerTurn> = Vec::new();
        for ((span, _), &label) in pieces.iter().zip(&labels) {
            let speaker = format!("S{}", order.iter().position(|&l| l == label).unwrap_or(0) + 1);
            match turns.last_mut() {
                Some(last) if last.speaker == speaker && span.start_ms <= last.end_ms + 300 => {
                    last.end_ms = last.end_ms.max(span.end_ms);
                }
                Some(last) if span.start_ms < last.end_ms => {
                    // Overlapping windows of two speakers meet halfway.
                    let middle = (span.start_ms + last.end_ms) / 2;
                    last.end_ms = middle;
                    turns.push(turn(speaker, Span { start_ms: middle, end_ms: span.end_ms }, &names[label]));
                }
                _ => turns.push(turn(speaker, *span, &names[label])),
            }
        }
        Ok(turns)
    }
}

fn turn(speaker: String, span: Span, name: &(Option<String>, f32)) -> SpeakerTurn {
    SpeakerTurn { start_ms: span.start_ms, end_ms: span.end_ms, speaker, character: name.0.clone(), score: name.1 }
}

pub fn unit(mut v: Vec<f32>) -> Vec<f32> {
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-12);
    v.iter_mut().for_each(|x| *x /= norm);
    v
}

pub fn cosine(a: &[f32], b: &[f32]) -> f32 {
    let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let na = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let nb = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    dot / (na * nb).max(1e-12)
}

/// Greedy online clustering: each print joins the closest speaker's running mean when it is at
/// least `same` alike, else starts a new speaker. Returns a speaker index per print.
pub fn cluster(prints: &[Vec<f32>], same: f32) -> Vec<usize> {
    let mut sums: Vec<Vec<f32>> = Vec::new();
    let mut labels = Vec::with_capacity(prints.len());
    for print in prints {
        let best = sums
            .iter()
            .enumerate()
            .map(|(index, sum)| (index, cosine(sum, print)))
            .max_by(|a, b| a.1.total_cmp(&b.1));
        match best {
            Some((index, score)) if score >= same => {
                sums[index].iter_mut().zip(print).for_each(|(s, v)| *s += v);
                labels.push(index);
            }
            _ => {
                sums.push(print.clone());
                labels.push(sums.len() - 1);
            }
        }
    }
    labels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clusters_by_direction() {
        let a = vec![1.0, 0.0, 0.0];
        let b = vec![0.0, 1.0, 0.0];
        let a2 = vec![0.9, 0.1, 0.0];
        assert_eq!(cluster(&[a.clone(), b, a2, a], 0.5), vec![0, 1, 0, 0]);
        assert!((cosine(&[1.0, 0.0], &[1.0, 0.0]) - 1.0).abs() < 1e-6);
    }
}
