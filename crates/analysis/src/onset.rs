// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! Hits: where a sound starts sharply (a door, a punch, a drum, a footstep). No model: spectral flux
//! of the log magnitude (only rises count), a moving-median threshold, and at least 50 ms between
//! hits. Used to put a sound effect or a cut exactly on a hit.

use realfft::RealFftPlanner;

const N_FFT: usize = 1024;
const HOP: usize = 256;

/// Hit times in ms of mono sound at `rate`. `sensitivity` 0…1, 0.5 by default; higher finds more.
pub fn onsets(audio: &[f32], rate: u32, sensitivity: f32) -> Vec<u64> {
    if audio.len() < N_FFT {
        return Vec::new();
    }
    let plan = RealFftPlanner::<f32>::new().plan_fft_forward(N_FFT);
    let mut input = plan.make_input_vec();
    let mut output = plan.make_output_vec();
    let window: Vec<f32> =
        (0..N_FFT).map(|i| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / N_FFT as f32).cos()).collect();
    let frames = (audio.len() - N_FFT) / HOP + 1;
    let mut previous = vec![0.0_f32; N_FFT / 2 + 1];
    let mut flux = Vec::with_capacity(frames);
    for f in 0..frames {
        let start = f * HOP;
        for k in 0..N_FFT {
            input[k] = audio[start + k] * window[k];
        }
        plan.process(&mut input, &mut output).expect("fft sizes match");
        let mut sum = 0.0;
        for (bin, c) in output.iter().enumerate() {
            let magnitude = (1.0 + 100.0 * (c.re * c.re + c.im * c.im).sqrt()).ln();
            sum += (magnitude - previous[bin]).max(0.0);
            previous[bin] = magnitude;
        }
        flux.push(sum);
    }
    if let Some(first) = flux.first_mut() {
        *first = 0.0;
    }
    let max = flux.iter().copied().fold(0.0_f32, f32::max);
    if max <= 0.0 {
        return Vec::new();
    }
    flux.iter_mut().for_each(|v| *v /= max);
    let frame_ms = HOP as f64 * 1000.0 / f64::from(rate);
    let half = ((150.0 / frame_ms).round() as usize).max(2);
    let delta = 0.25 * (1.0 - sensitivity.clamp(0.0, 1.0)) + 0.02;
    let gap = (50.0 / frame_ms).ceil() as usize;
    let mut hits: Vec<usize> = Vec::new();
    for i in 1..frames.saturating_sub(1) {
        let from = i.saturating_sub(half);
        let to = (i + half + 1).min(frames);
        let mut around: Vec<f32> = flux[from..to].to_vec();
        around.sort_by(f32::total_cmp);
        let median = around[around.len() / 2];
        let peak = flux[i] >= flux[i - 1] && flux[i] > flux[i + 1];
        if peak && flux[i] > median + delta && hits.last().is_none_or(|&last| i - last >= gap) {
            hits.push(i);
        }
    }
    // A hit shows when it reaches the centre region of the window.
    hits.iter().map(|&i| ((i * HOP + N_FFT / 2) as f64 * 1000.0 / f64::from(rate)).round() as u64).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clicks_are_found_near_their_time() {
        let rate = 22_050;
        let mut audio = vec![0.0_f32; rate as usize * 3];
        for at in [0.5_f64, 1.25, 2.0] {
            let start = (at * f64::from(rate)) as usize;
            for k in 0..800 {
                audio[start + k] = ((k as f32) * 0.3).sin() * (-(k as f32) / 200.0).exp();
            }
        }
        let found = onsets(&audio, rate, 0.5);
        assert_eq!(found.len(), 3, "{found:?}");
        for (hit, want) in found.iter().zip([500_u64, 1250, 2000]) {
            assert!((*hit as i64 - want as i64).abs() <= 30, "{hit} vs {want}");
        }
    }
}
