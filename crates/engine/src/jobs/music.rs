// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! Songs, background music and sound effects on audio.cpp. Songs and BGM: ACE-Step 1.5 XL SFT (MIT;
//! BGM is the same model with an instrumental tag, so no second music model is loaded), or YuE2 when
//! the person put it in the folder and accepted its terms. Effects: Stable Audio 3 Small-SFX (any
//! CPU) or Medium. Songs and BGM get their beats and BPM in their card right away.

use super::{Ctx, analyze};
use crate::{audiocpp, catalog, models, words};
use anyhow::{Result, ensure};
use ingodaudio_contracts::{Generator, SoundCard, SoundKind};
use serde_json::json;
use std::{path::{Path, PathBuf}, time::Duration};

#[allow(clippy::too_many_arguments)]
pub fn music(ctx: &mut Ctx, prompt: &str, lyrics: &str, seconds: f32, model: &str, bgm: bool, seed: Option<u64>, title: &str) -> Result<Vec<PathBuf>> {
    let engine = ctx.engine;
    ensure!(!prompt.trim().is_empty(), "ต้องบรรยายแนวเพลง / describe the music");
    ensure!((5.0..=300.0).contains(&seconds), "ความยาว 5–300 วินาที / 5–300 seconds");
    let seed = seed.unwrap_or(42);
    let runtime = audiocpp::require(&engine.settings)?;
    let work = engine.scratch("music")?;
    let out = work.join("music.wav");
    let entry = catalog::get(model).ok_or_else(|| anyhow::anyhow!("unknown music model {model}"))?;
    let backend = audiocpp::backend(&engine.settings, ctx.hardware, entry.min_vram_gb, false);
    let lyrics = if bgm || lyrics.trim().is_empty() { "[Instrumental]".to_string() } else { lyrics.trim().to_string() };
    let mut args: Vec<String> = vec!["--task".into(), "gen".into()];
    let settings_used;
    match model {
        "yue2" => {
            ensure!(engine.settings.accepted.yue2.is_some(), "ยังไม่ได้ยอมรับเงื่อนไข YuE2 (⚙ ตั้งค่า) / accept the YuE2 terms in Settings first");
            let dir = engine.model_file("yue2", 0)?.parent().map(Path::to_path_buf).unwrap_or_default();
            args.extend(["--family".into(), "yue2".into(), "--model".into(), dir.display().to_string()]);
            let lyric_text = if bgm { String::new() } else { lyrics.clone() };
            for (key, value) in [("style", prompt.trim().to_string()), ("lyrics", lyric_text), ("seed", seed.to_string())] {
                args.extend(["--request-option".into(), format!("{key}={value}")]);
            }
            settings_used = json!({"engine": "audio.cpp yue2"});
        }
        _ => {
            let gguf = engine.model_file("ace-step-xl-sft", 0)?;
            args.extend(["--family".into(), "ace_step".into(), "--model".into(), gguf.display().to_string()]);
            args.extend(["--load-option".into(), "dit_model_path=acestep-v15-xl-sft".into()]);
            let language = if words::is_thai(&lyrics) { "th" } else { "" };
            let mut options = vec![
                ("route", "text2music".to_string()),
                ("lyrics", lyrics.clone()),
                ("duration_sec", format!("{seconds:.1}")),
                ("seed", seed.to_string()),
                ("num_inference_steps", "32".into()),
                ("guidance_scale", "7.0".into()),
            ];
            if !language.is_empty() {
                options.push(("language", language.into()));
            }
            args.extend(["--text".into(), prompt.trim().to_string()]);
            for (key, value) in &options {
                args.extend(["--request-option".into(), format!("{key}={value}")]);
            }
            settings_used = json!({"steps": 32, "guidance": 7.0, "route": "text2music"});
        }
    }
    args.extend(backend.args());
    args.extend(["--threads".into(), engine.threads().to_string(), "--out".into(), out.display().to_string()]);
    ctx.say(&format!("สร้างเพลงด้วย {} บน {} / making music", entry.name, backend.label()));
    let cancelled = ctx.cancelled;
    audiocpp::run_cli(&runtime, &args, &work.join("music.log"), None, Duration::from_secs(4 * 3600), &mut || cancelled())?;
    ensure!(out.is_file(), "audio.cpp ไม่ได้สร้างไฟล์ / no file was made: {}", audiocpp::last_line(&work.join("music.log")));
    let card = SoundCard {
        title: if title.trim().is_empty() { prompt.chars().take(40).collect() } else { title.trim().into() },
        text: if bgm { String::new() } else { lyrics },
        generator: Some(Generator { model: model.into(), license: entry.license.clone(), prompt: prompt.trim().into(), seed: Some(seed), settings: settings_used, ai: true }),
        ..Default::default()
    };
    let kind = if bgm { SoundKind::Bgm } else { SoundKind::Song };
    let saved = engine.library()?.add_sound(kind, &out, card)?;
    let _ = std::fs::remove_dir_all(&work);
    let path = PathBuf::from(&saved.path);
    if models::installed(engine, "beat-this") {
        let _ = analyze::analyze(ctx, &path, false);
    }
    Ok(vec![path])
}

pub fn sfx(ctx: &mut Ctx, prompt: &str, seconds: f32, model: &str, takes: u32, seed: Option<u64>, title: &str) -> Result<Vec<PathBuf>> {
    let engine = ctx.engine;
    ensure!(!prompt.trim().is_empty(), "ต้องบรรยายเสียง / describe the sound");
    ensure!((0.5..=120.0).contains(&seconds), "ความยาว 0.5–120 วินาที / 0.5–120 seconds");
    let entry = catalog::get(model).filter(|m| m.id.starts_with("sa3")).ok_or_else(|| anyhow::anyhow!("unknown effects model {model}"))?;
    let gguf = engine.model_file(model, 0)?;
    let runtime = audiocpp::require(&engine.settings)?;
    // Small-SFX is quick on the CPU; Medium wants a GPU when there is one.
    let backend = audiocpp::backend(&engine.settings, ctx.hardware, entry.min_vram_gb, model == "sa3-small-sfx");
    let work = engine.scratch("sfx")?;
    let library = engine.library()?;
    let mut out = Vec::new();
    let first = seed.unwrap_or(11);
    for take in 0..takes.clamp(1, 8) {
        ctx.check()?;
        let seed = first + u64::from(take);
        ctx.say(&format!("SFX {}/{} บน {} / effect", take + 1, takes.max(1), backend.label()));
        let wav = work.join(format!("take-{take}.wav"));
        let mut args: Vec<String> = vec!["--task".into(), "gen".into(), "--family".into(), "stable_audio".into(), "--model".into(), gguf.display().to_string()];
        for (key, value) in [("prompt", prompt.trim().to_string()), ("duration_sec", format!("{seconds:.2}")), ("seed", seed.to_string())] {
            args.extend(["--request-option".into(), format!("{key}={value}")]);
        }
        args.extend(backend.args());
        args.extend(["--threads".into(), engine.threads().to_string(), "--out".into(), wav.display().to_string()]);
        let cancelled = ctx.cancelled;
        audiocpp::run_cli(&runtime, &args, &work.join("sfx.log"), None, Duration::from_secs(3600), &mut || cancelled())?;
        let card = SoundCard {
            title: if title.trim().is_empty() { prompt.chars().take(40).collect() } else { title.trim().into() },
            generator: Some(Generator { model: model.into(), license: entry.license.clone(), prompt: prompt.trim().into(), seed: Some(seed), ai: true, ..Default::default() }),
            tags: vec![format!("take={}", take + 1)],
            ..Default::default()
        };
        out.push(PathBuf::from(library.add_sound(SoundKind::Sfx, &wav, card)?.path));
    }
    let _ = std::fs::remove_dir_all(&work);
    Ok(out)
}
