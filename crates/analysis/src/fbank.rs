// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! Kaldi log-mel filter banks (what CAM++ and most speaker models were trained on): 25 ms frames
//! every 10 ms, DC removed, pre-emphasis 0.97, Povey window, 512-point power spectrum, mel bins
//! from 20 Hz to Nyquist − 400 Hz, natural log with the float epsilon as floor. Edge frames are
//! filled by reflection (Kaldi's `snip_edges = false`).

use realfft::RealFftPlanner;

pub struct Fbank {
    bins: usize,
    frame: usize,
    shift: usize,
    fft: usize,
    window: Vec<f32>,
    /// One row of FFT-bin weights per mel bin, with the first non-zero bin.
    filters: Vec<(usize, Vec<f32>)>,
}

impl Fbank {
    pub fn new(rate: u32, bins: usize) -> Self {
        let frame = (rate as usize * 25) / 1000;
        let shift = (rate as usize * 10) / 1000;
        let fft = frame.next_power_of_two();
        let window = (0..frame)
            .map(|i| {
                let hann = 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / (frame - 1) as f64).cos();
                hann.powf(0.85) as f32
            })
            .collect();
        let mel = |hz: f64| 1127.0 * (1.0 + hz / 700.0).ln();
        let nyquist = f64::from(rate) / 2.0;
        let (low, high) = (mel(20.0), mel(nyquist - 400.0));
        let delta = (high - low) / (bins + 1) as f64;
        let spectrum_bins = fft / 2;
        let filters = (0..bins)
            .map(|bin| {
                let (left, center, right) =
                    (low + bin as f64 * delta, low + (bin + 1) as f64 * delta, low + (bin + 2) as f64 * delta);
                let mut first = usize::MAX;
                let mut weights = Vec::new();
                for k in 0..spectrum_bins {
                    let m = mel(k as f64 * f64::from(rate) / fft as f64);
                    if m > left && m < right {
                        let weight = if m <= center { (m - left) / (center - left) } else { (right - m) / (right - center) };
                        if first == usize::MAX {
                            first = k;
                        }
                        weights.push(weight as f32);
                    } else if first != usize::MAX {
                        break;
                    }
                }
                (first.min(spectrum_bins), weights)
            })
            .collect();
        Self { bins, frame, shift, fft, window, filters }
    }

    /// Frames × bins, row-major.
    pub fn compute(&self, audio: &[f32]) -> (Vec<f32>, usize) {
        if audio.is_empty() {
            return (Vec::new(), 0);
        }
        let frames = (audio.len() + self.shift / 2) / self.shift;
        let n = audio.len() as isize;
        let reflect = |mut i: isize| -> f32 {
            while i < 0 || i >= n {
                i = if i < 0 { -i - 1 } else { 2 * n - 1 - i };
            }
            audio[i as usize]
        };
        let plan = RealFftPlanner::<f32>::new().plan_fft_forward(self.fft);
        let mut input = plan.make_input_vec();
        let mut output = plan.make_output_vec();
        let mut out = vec![0.0_f32; frames * self.bins];
        let mut piece = vec![0.0_f32; self.frame];
        let mut power = vec![0.0_f32; self.fft / 2 + 1];
        for f in 0..frames {
            let start = (f * self.shift) as isize + (self.shift / 2) as isize - (self.frame / 2) as isize;
            for (k, slot) in piece.iter_mut().enumerate() {
                *slot = reflect(start + k as isize);
            }
            let mean = piece.iter().sum::<f32>() / self.frame as f32;
            piece.iter_mut().for_each(|v| *v -= mean);
            for k in (1..self.frame).rev() {
                piece[k] -= 0.97 * piece[k - 1];
            }
            piece[0] -= 0.97 * piece[0];
            input.fill(0.0);
            for k in 0..self.frame {
                input[k] = piece[k] * self.window[k];
            }
            plan.process(&mut input, &mut output).expect("fft sizes match");
            for (value, c) in power.iter_mut().zip(&output) {
                *value = c.re * c.re + c.im * c.im;
            }
            for (bin, (first, weights)) in self.filters.iter().enumerate() {
                let energy: f32 = weights.iter().zip(&power[*first..]).map(|(w, p)| w * p).sum();
                out[f * self.bins + bin] = energy.max(f32::EPSILON).ln();
            }
        }
        (out, frames)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_has_a_hundred_frames_and_tones_land_in_their_bins() {
        let bank = Fbank::new(16_000, 80);
        let tone: Vec<f32> = (0..16_000).map(|i| (2.0 * std::f32::consts::PI * 1000.0 * i as f32 / 16_000.0).sin() * 0.5).collect();
        let (features, frames) = bank.compute(&tone);
        assert_eq!(frames, 100);
        let row = &features[50 * 80..51 * 80];
        let loudest = row.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap().0;
        // 1 kHz is bin 27.5 of 80 between 20 Hz and 7.6 kHz on the Kaldi mel scale.
        assert!((26..=28).contains(&loudest), "{loudest}");
    }
}
