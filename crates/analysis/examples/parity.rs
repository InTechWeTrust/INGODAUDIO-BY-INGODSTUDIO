// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! Developer check against the Python originals (not shipped):
//!   parity beat MODEL.onnx file.wav        beat times, BPM, meter as JSON
//!   parity print MODEL.onnx file.wav       the CAM++ voice print as JSON
//!   parity vad MODEL.onnx file.wav         speech spans

use anyhow::Result;
use ingodaudio_analysis::{beat::BeatThis, decode, speaker::Speaker, vad};
use std::path::Path;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let ffmpeg = Path::new("ffmpeg");
    let (model, file) = (Path::new(&args[2]), Path::new(&args[3]));
    match args[1].as_str() {
        "beat" => {
            let audio = decode(ffmpeg, file, 22_050)?;
            let t = std::time::Instant::now();
            let found = BeatThis::load(model, 8)?.beats(&audio)?;
            println!("{}", serde_json::json!({"beats": found.beats_ms, "downbeats": found.downbeats_ms, "bpm": found.bpm, "meter": found.meter, "seconds": t.elapsed().as_secs_f64()}));
        }
        "print" => {
            let audio = decode(ffmpeg, file, 16_000)?;
            println!("{}", serde_json::json!(Speaker::load(model, 4)?.print(&audio)?));
        }
        "vad" => {
            let audio = decode(ffmpeg, file, 16_000)?;
            let spans = vad::Vad::load(model)?.speech(&audio, vad::Options::default())?;
            println!("{}", serde_json::to_string(&spans)?);
        }
        other => anyhow::bail!("unknown {other}"),
    }
    Ok(())
}
