// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! Beats and downbeats: Beat This! (CPJKU / JKU Linz, MIT; checkpoint `final0`, exported to ONNX
//! by INGODSTUDIO and checked against PyTorch to 2e-5). A Rust port of its inference: the log-mel
//! spectrogram of torchaudio at 22.05 kHz (50 frames a second), chunks of 1500 frames with 6-frame
//! borders (first chunk wins), and its "minimal" peak picking. BPM is 60 / the median gap between
//! beats and the meter the commonest count of beats between downbeats.

use anyhow::{Context, Result};
use ort::{session::Session, value::Tensor};
use realfft::RealFftPlanner;
use std::path::Path;

pub const FILE: &str = "beat_this_final0.onnx";
pub const RATE: u32 = 22_050;
pub const FPS: f64 = 50.0;
const N_FFT: usize = 1024;
const HOP: usize = 441;
const MELS: usize = 128;
const CHUNK: usize = 1500;
const BORDER: usize = 6;

pub struct Beats {
    pub beats_ms: Vec<u64>,
    pub downbeats_ms: Vec<u64>,
    pub bpm: Option<f32>,
    pub meter: Option<u32>,
}

pub struct BeatThis {
    session: Session,
    filters: Vec<Vec<f32>>,
    window: Vec<f32>,
}

impl BeatThis {
    pub fn load(file: &Path, threads: usize) -> Result<Self> {
        let window = (0..N_FFT)
            .map(|i| (0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / N_FFT as f64).cos()) as f32)
            .collect();
        Ok(Self {
            session: ingod_onnx::session(file, threads).context("load Beat This!")?,
            filters: slaney_filters(RATE, N_FFT, MELS, 30.0, 11_000.0),
            window,
        })
    }

    /// torchaudio's MelSpectrogram (centered, reflect padding, magnitude normalised by the frame
    /// length) then log1p(1000·x): frames × 128.
    pub fn spectrogram(&self, audio: &[f32]) -> (Vec<f32>, usize) {
        let frames = audio.len() / HOP + 1;
        let pad = N_FFT / 2;
        let n = audio.len() as isize;
        let reflect = |mut i: isize| -> f32 {
            if n == 0 {
                return 0.0;
            }
            if n == 1 {
                return audio[0];
            }
            while i < 0 || i >= n {
                i = if i < 0 { -i } else { 2 * (n - 1) - i };
            }
            audio[i as usize]
        };
        let plan = RealFftPlanner::<f32>::new().plan_fft_forward(N_FFT);
        let mut input = plan.make_input_vec();
        let mut output = plan.make_output_vec();
        let scale = 1.0 / (N_FFT as f32).sqrt();
        let mut magnitude = vec![0.0_f32; N_FFT / 2 + 1];
        let mut out = vec![0.0_f32; frames * MELS];
        for f in 0..frames {
            let start = (f * HOP) as isize - pad as isize;
            for (k, slot) in input.iter_mut().enumerate() {
                *slot = reflect(start + k as isize) * self.window[k];
            }
            plan.process(&mut input, &mut output).expect("fft sizes match");
            for (m, c) in magnitude.iter_mut().zip(&output) {
                *m = (c.re * c.re + c.im * c.im).sqrt() * scale;
            }
            for (bin, row) in self.filters.iter().enumerate() {
                let energy: f32 = row.iter().zip(&magnitude).map(|(w, m)| w * m).sum();
                out[f * MELS + bin] = (1000.0 * energy).ln_1p();
            }
        }
        (out, frames)
    }

    /// Frame logits of beats and downbeats over the whole piece.
    pub fn logits(&mut self, spect: &[f32], frames: usize) -> Result<(Vec<f32>, Vec<f32>)> {
        let mut beat = vec![-1000.0_f32; frames];
        let mut down = vec![-1000.0_f32; frames];
        let step = CHUNK - 2 * BORDER;
        let mut starts: Vec<isize> = (0..)
            .map(|i| -(BORDER as isize) + (i * step) as isize)
            .take_while(|&s| s < frames as isize - BORDER as isize)
            .collect();
        if starts.is_empty() {
            starts.push(-(BORDER as isize));
        }
        if frames > step
            && let Some(last) = starts.last_mut()
        {
            *last = frames as isize - (CHUNK - BORDER) as isize;
        }
        // First chunk wins: run in reverse so earlier chunks overwrite.
        for &start in starts.iter().rev() {
            let from = start.max(0) as usize;
            let to = ((start + CHUNK as isize) as usize).min(frames);
            let left = (-start).max(0) as usize;
            let right = (start + CHUNK as isize - frames as isize).clamp(0, BORDER as isize) as usize;
            let length = left + (to - from) + right;
            let mut chunk = vec![0.0_f32; length * MELS];
            chunk[left * MELS..(left + to - from) * MELS].copy_from_slice(&spect[from * MELS..to * MELS]);
            let outputs = self.session.run(ort::inputs![
                "spect" => Tensor::from_array(([1_usize, length, MELS], chunk))?,
            ])?;
            let (_, b) = outputs["beat"].try_extract_tensor::<f32>()?;
            let (_, d) = outputs["downbeat"].try_extract_tensor::<f32>()?;
            for i in BORDER..length.saturating_sub(BORDER) {
                let target = start + i as isize;
                if target >= 0 && (target as usize) < frames {
                    beat[target as usize] = b[i];
                    down[target as usize] = d[i];
                }
            }
        }
        Ok((beat, down))
    }

    /// Beats of 22.05 kHz mono sound.
    pub fn beats(&mut self, audio: &[f32]) -> Result<Beats> {
        let (spect, frames) = self.spectrogram(audio);
        let (beat, down) = self.logits(&spect, frames)?;
        Ok(summarise(&beat, &down))
    }
}

/// Peak picking ("minimal"), downbeats moved to the nearest beat, BPM and meter.
pub fn summarise(beat: &[f32], down: &[f32]) -> Beats {
    let beat_frames = peaks(beat);
    let mut down_frames = peaks(down);
    let beats_s: Vec<f64> = beat_frames.iter().map(|f| f / FPS).collect();
    let mut downs_s: Vec<f64> = down_frames.drain(..).map(|f| f / FPS).collect();
    if !beats_s.is_empty() {
        for d in &mut downs_s {
            *d = *beats_s.iter().min_by(|a, b| (*a - *d).abs().total_cmp(&(*b - *d).abs())).unwrap();
        }
    }
    downs_s.dedup();
    let to_ms = |s: &f64| (s * 1000.0).round() as u64;
    let beats_ms: Vec<u64> = beats_s.iter().map(to_ms).collect();
    let downbeats_ms: Vec<u64> = downs_s.iter().map(to_ms).collect();
    let bpm = {
        let mut gaps: Vec<f64> = beats_s.windows(2).map(|w| w[1] - w[0]).filter(|g| *g > 0.0).collect();
        gaps.sort_by(f64::total_cmp);
        gaps.get(gaps.len() / 2).map(|median| (60.0 / median) as f32)
    };
    let meter = {
        let mut counts = std::collections::HashMap::<u32, u32>::new();
        for pair in downbeats_ms.windows(2) {
            let inside = beats_ms.iter().filter(|&&b| b >= pair[0] && b < pair[1]).count() as u32;
            if (2..=12).contains(&inside) {
                *counts.entry(inside).or_default() += 1;
            }
        }
        counts.into_iter().max_by_key(|(meter, count)| (*count, u32::MAX - meter)).map(|(meter, _)| meter)
    };
    Beats { beats_ms, downbeats_ms, bpm, meter }
}

/// Maxima within ±3 frames with probability over 0.5, neighbours averaged (Beat This's
/// `deduplicate_peaks`, width 1). Frame numbers, possibly fractional.
fn peaks(logits: &[f32]) -> Vec<f64> {
    let n = logits.len();
    let mut frames: Vec<usize> = Vec::new();
    for i in 0..n {
        let from = i.saturating_sub(3);
        let to = (i + 4).min(n);
        let max = logits[from..to].iter().copied().fold(f32::NEG_INFINITY, f32::max);
        if logits[i] == max && logits[i] > 0.0 {
            frames.push(i);
        }
    }
    let mut out = Vec::new();
    let mut iter = frames.into_iter();
    let Some(first) = iter.next() else { return out };
    let (mut p, mut c) = (first as f64, 1.0);
    let mut last = first;
    for next in iter {
        if next - last <= 1 {
            c += 1.0;
            p += (next as f64 - p) / c;
        } else {
            out.push(p);
            p = next as f64;
            c = 1.0;
        }
        last = next;
    }
    out.push(p);
    out
}

/// torchaudio `melscale_fbanks` with the Slaney mel scale and no normalisation: one row of
/// weights over the n_fft/2+1 bins per mel band.
fn slaney_filters(rate: u32, n_fft: usize, mels: usize, f_min: f64, f_max: f64) -> Vec<Vec<f32>> {
    let to_mel = |hz: f64| {
        if hz < 1000.0 { hz / (200.0 / 3.0) } else { 15.0 + (hz / 1000.0).ln() / (6.4_f64.ln() / 27.0) }
    };
    let to_hz = |mel: f64| {
        if mel < 15.0 { mel * (200.0 / 3.0) } else { 1000.0 * ((mel - 15.0) * (6.4_f64.ln() / 27.0)).exp() }
    };
    let bins = n_fft / 2 + 1;
    let all: Vec<f64> = (0..bins).map(|i| i as f64 * f64::from(rate) / 2.0 / (bins - 1) as f64).collect();
    let (m_min, m_max) = (to_mel(f_min), to_mel(f_max));
    let points: Vec<f64> = (0..mels + 2).map(|i| to_hz(m_min + (m_max - m_min) * i as f64 / (mels + 1) as f64)).collect();
    (0..mels)
        .map(|m| {
            all.iter()
                .map(|&f| {
                    let down = (f - points[m]) / (points[m + 1] - points[m]);
                    let up = (points[m + 2] - f) / (points[m + 2] - points[m + 1]);
                    down.min(up).max(0.0) as f32
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peaks_bpm_and_meter_from_logits() {
        // A beat every 25 frames (0.5 s = 120 BPM), a downbeat on every 4th.
        let mut beat = vec![-5.0_f32; 1000];
        let mut down = vec![-5.0_f32; 1000];
        for (n, f) in (10..1000).step_by(25).enumerate() {
            beat[f] = 3.0;
            if n % 4 == 0 {
                down[f + 1] = 2.0;
            }
        }
        let found = summarise(&beat, &down);
        assert_eq!(found.beats_ms[0], 200);
        assert!((found.bpm.unwrap() - 120.0).abs() < 0.01);
        assert_eq!(found.meter, Some(4));
        assert_eq!(found.downbeats_ms[1], found.beats_ms[4]);
    }

    #[test]
    fn slaney_filters_cover_the_range() {
        let filters = slaney_filters(22_050, 1024, 128, 30.0, 11_000.0);
        assert_eq!(filters.len(), 128);
        assert!(filters.iter().all(|row| row.iter().any(|w| *w > 0.0)));
    }
}
