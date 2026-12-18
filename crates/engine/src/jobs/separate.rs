// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! Speech, music and effects out of a film's sound: Bandit v2 (weights CC BY-SA 4.0) on ONNX
//! Runtime, CPU, 48 kHz. The three stems go to `stems/` with cards.

use super::{Ctx, stem};
use anyhow::{Result, ensure};
use ingodaudio_contracts::{Generator, SoundCard, SoundKind};
use std::{
    path::{Path, PathBuf},
    process::Command,
};

pub fn separate(ctx: &mut Ctx, file: &Path) -> Result<Vec<PathBuf>> {
    let engine = ctx.engine;
    ensure!(file.is_file(), "ไม่พบไฟล์ / file not found: {}", file.display());
    let model = engine.model_file("bandit-v2", 0)?;
    let work = engine.scratch("stems")?;
    let input = work.join("input.wav");
    ctx.say("เตรียมเสียง 48 kHz / preparing 48 kHz sound");
    let mut command = Command::new(engine.ffmpeg());
    command.args(["-hide_banner", "-loglevel", "error", "-nostdin", "-y", "-i"]).arg(file).args(["-vn", "-ar", "48000", "-ac", "2", "-c:a", "pcm_s16le"]).arg(&input);
    let status = ingod_process::run(&mut command, std::time::Duration::from_secs(3600), || Ok(false))?;
    ensure!(status.success() && input.is_file(), "FFmpeg อ่านไฟล์ไม่ได้ / FFmpeg could not read {}", file.display());
    ctx.say("แยกเสียง (Bandit v2) / splitting");
    let mut bandit = ingod_asr::stems::Bandit::load(&model, engine.threads())?;
    let cancelled = ctx.cancelled;
    let stems = bandit.split(&input, &work, || Ok(cancelled()))?;
    let library = engine.library()?;
    let name = stem(file);
    let mut out = Vec::new();
    for path in stems {
        let part = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
        let card = SoundCard {
            title: format!("{name} {part}"),
            generator: Some(Generator { model: "bandit-v2".into(), license: "CC BY-SA 4.0".into(), ai: true, ..Default::default() }),
            tags: vec![format!("stem={part}"), format!("source={}", file.display())],
            ..Default::default()
        };
        out.push(PathBuf::from(library.add_sound(SoundKind::Stem, &path, card)?.path));
    }
    let _ = std::fs::remove_dir_all(&work);
    Ok(out)
}
