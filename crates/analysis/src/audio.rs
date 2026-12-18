// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! Sound in and out: any audio or video file through FFmpeg, WAV out through hound.

use anyhow::{Context, Result, ensure};
use std::{
    io::Read,
    path::Path,
    process::{Command, Stdio},
};

/// Mono 32-bit float samples of any audio or video file at `rate`, through FFmpeg.
pub fn decode(ffmpeg: &Path, file: &Path, rate: u32) -> Result<Vec<f32>> {
    ensure!(file.is_file(), "ไม่พบไฟล์ / file not found: {}", file.display());
    let mut command = Command::new(ffmpeg);
    command
        .args(["-hide_banner", "-loglevel", "error", "-nostdin", "-i"])
        .arg(file)
        .args(["-vn", "-ac", "1", "-ar", &rate.to_string(), "-f", "f32le", "-acodec", "pcm_f32le", "pipe:1"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let mut child = command.spawn().with_context(|| format!("start FFmpeg ({})", ffmpeg.display()))?;
    let mut bytes = Vec::new();
    child.stdout.take().context("FFmpeg gave no output")?.read_to_end(&mut bytes)?;
    let mut error = String::new();
    if let Some(mut stderr) = child.stderr.take() {
        let _ = stderr.read_to_string(&mut error);
    }
    let status = child.wait()?;
    ensure!(status.success(), "FFmpeg could not read {}: {}", file.display(), error.trim());
    Ok(bytes.as_chunks::<4>().0.iter().map(|four| f32::from_le_bytes(*four)).collect())
}

/// Write mono 16-bit PCM.
pub fn write_wav(path: &Path, rate: u32, samples: &[f32]) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let spec = hound::WavSpec { channels: 1, sample_rate: rate, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut writer = hound::WavWriter::create(path, spec)?;
    for sample in samples {
        writer.write_sample((sample.clamp(-1.0, 1.0) * 32767.0).round() as i16)?;
    }
    writer.finalize()?;
    Ok(())
}

/// Length and sample rate of a WAV file.
pub fn wav_info(path: &Path) -> Result<(f64, u32)> {
    let reader = hound::WavReader::open(path)?;
    let spec = reader.spec();
    Ok((f64::from(reader.duration()) / f64::from(spec.sample_rate), spec.sample_rate))
}

/// Linear resampling, enough for analysis (never used for sound people hear).
pub fn resample(samples: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to || samples.is_empty() {
        return samples.to_vec();
    }
    let ratio = f64::from(from) / f64::from(to);
    let count = (samples.len() as f64 / ratio).floor() as usize;
    (0..count)
        .map(|index| {
            let position = index as f64 * ratio;
            let left = position.floor() as usize;
            let right = (left + 1).min(samples.len() - 1);
            let fraction = (position - left as f64) as f32;
            samples[left] * (1.0 - fraction) + samples[right] * fraction
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_round_trip_and_resample() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tone.wav");
        let tone: Vec<f32> = (0..16_000).map(|i| (i as f32 * 0.05).sin() * 0.5).collect();
        write_wav(&path, 16_000, &tone).unwrap();
        let (seconds, rate) = wav_info(&path).unwrap();
        assert_eq!(rate, 16_000);
        assert!((seconds - 1.0).abs() < 1e-6);
        assert_eq!(resample(&tone, 16_000, 8_000).len(), 8_000);
    }
}
