// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! What is in a sound, on the CPU with no Python. Each part is its own model or plain signal code:
//! - [`vad`]: where people speak (Silero VAD, MIT)
//! - [`speaker`]: who speaks, and which library character it sounds like (CAM++ from 3D-Speaker, Apache-2.0)
//! - [`beat`]: beats, downbeats, BPM and beats per bar (Beat This!, MIT)
//! - [`onset`]: hits, where a sound starts sharply (spectral flux, no model)
//! - [`markers`]: the times as CSV, a DaVinci Resolve EDL or INGODVDO JSON

pub mod audio;
pub mod beat;
pub mod fbank;
pub mod markers;
pub mod onset;
pub mod speaker;
pub mod vad;

pub use audio::{decode, write_wav};

/// Milliseconds of `samples` at `rate`.
pub fn ms(samples: usize, rate: u32) -> u64 {
    (samples as f64 * 1000.0 / f64::from(rate)).round() as u64
}
