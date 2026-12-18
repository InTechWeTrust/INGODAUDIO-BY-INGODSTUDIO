// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! Words and timed subtitles. Thai: OpenThai2.1 ASR Edge on the CPU, timed by its own token frames
//! (and by the script's lines when the script is given). Other languages: Qwen3-ASR on audio.cpp,
//! one batch of speech pieces cut by Silero VAD, each piece timed by its span. Then speakers (CAM++),
//! named after library characters when a voice matches a master.

use super::{Ctx, analyze::{known_voices, speech_spans}, stem};
use crate::{audiocpp, models, subtitle};
use anyhow::{Context, Result, ensure};
use ingodaudio_analysis::{decode, ms, speaker::Speaker, write_wav};
use ingodaudio_contracts::{Analysis, Span, SpeakerTurn, TimedText};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

const RATE: u32 = 16_000;
/// Longest piece of speech sent to Qwen3-ASR at once.
const PIECE_MS: u64 = 25_000;

pub fn transcribe(ctx: &mut Ctx, file: &Path, language: &str, speakers: bool, script: &[String], out_dir: &str) -> Result<Vec<PathBuf>> {
    let engine = ctx.engine;
    ctx.say("อ่านไฟล์ / reading the file");
    let audio = decode(&engine.ffmpeg(), file, RATE)?;
    ensure!(!audio.is_empty(), "ไฟล์ไม่มีเสียง / the file has no sound");
    let duration_ms = ms(audio.len(), RATE);
    ctx.say("หาช่วงที่มีคนพูด / finding speech");
    let speech = speech_spans(engine, &audio)?;
    ctx.check()?;
    let script: Vec<String> = script.iter().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    let mut lines = if language == "th" {
        ctx.say("ถอดเสียงไทย (OpenThai Edge) / Thai speech to text");
        thai(ctx, &audio, &script)?
    } else {
        ctx.say("ถอดเสียง (Qwen3-ASR) / speech to text");
        other(ctx, &audio, &speech, language)?
    };
    ctx.check()?;
    let mut turns: Vec<SpeakerTurn> = Vec::new();
    if speakers && models::installed(engine, "campp") {
        ctx.say("แยกผู้พูด (CAM++) / finding speakers");
        let mut model = Speaker::load(&engine.model_file("campp", 0)?, engine.threads())?;
        let known = known_voices(engine, &mut model)?;
        turns = model.diarize(&audio, &speech, &known)?;
        for line in &mut lines {
            line.speaker = who(&turns, line);
        }
    }
    let analysis = Analysis { duration_ms, speech, speakers: turns, lines: lines.clone(), ..Default::default() };
    let out = if out_dir.trim().is_empty() { engine.library()?.subtitles().join(stem(file)) } else { PathBuf::from(out_dir) };
    fs::create_dir_all(&out)?;
    let name = stem(file);
    let suffix = if language == "th" { "th".to_string() } else { language.to_string() };
    let files = [
        (out.join(format!("{name}.{suffix}.srt")), subtitle::srt(&lines)),
        (out.join(format!("{name}.{suffix}.vtt")), subtitle::vtt(&lines)),
        (out.join(format!("{name}.{suffix}.txt")), subtitle::text(&lines)),
        (out.join(format!("{name}.analysis.json")), serde_json::to_string_pretty(&analysis)?),
    ];
    for (path, text) in &files {
        fs::write(path, text)?;
    }
    ctx.say(&format!("เสร็จ {} บรรทัด / done, {} lines", lines.len(), lines.len()));
    Ok(files.into_iter().map(|(path, _)| path).collect())
}

/// The speaker whose turns overlap the line most.
fn who(turns: &[SpeakerTurn], line: &TimedText) -> Option<String> {
    turns
        .iter()
        .map(|t| (t, t.end_ms.min(line.end_ms).saturating_sub(t.start_ms.max(line.start_ms))))
        .filter(|(_, overlap)| *overlap > 0)
        .max_by_key(|(_, overlap)| *overlap)
        .map(|(t, _)| t.character.clone().unwrap_or_else(|| t.speaker.clone()))
}

fn thai(ctx: &mut Ctx, audio: &[f32], script: &[String]) -> Result<Vec<TimedText>> {
    let engine = ctx.engine;
    let dir = engine.model_file("openthai-edge", 0)?.parent().context("OpenThai folder")?.to_path_buf();
    let mut model = ingod_asr::openthai::OpenThai::load(&dir, engine.threads())?;
    let hearing = ingod_asr::cues::hear(&mut model, audio)?;
    let cues = if script.is_empty() { hearing.cues() } else { hearing.script_cues(script) };
    Ok(cues
        .into_iter()
        .filter(|c| !c.text.trim().is_empty())
        .map(|c| TimedText { start_ms: (c.start * 1000.0).round() as u64, end_ms: (c.end * 1000.0).round() as u64, text: c.text, speaker: None })
        .collect())
}

/// Speech spans joined into pieces of at most [`PIECE_MS`] (a longer span is cut evenly).
pub(crate) fn pieces(speech: &[Span]) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    for span in speech {
        let length = span.end_ms - span.start_ms;
        if length > PIECE_MS {
            let parts = length.div_ceil(PIECE_MS);
            let size = length / parts;
            for i in 0..parts {
                let end = if i + 1 == parts { span.end_ms } else { span.start_ms + (i + 1) * size };
                out.push(Span { start_ms: span.start_ms + i * size, end_ms: end });
            }
            continue;
        }
        match out.last_mut() {
            // Only pieces that touch, or a piece too short to hear alone, join the one before.
            Some(last) if span.end_ms - last.start_ms <= PIECE_MS && (span.start_ms - last.end_ms < 300 || last.end_ms - last.start_ms < 1000) => last.end_ms = span.end_ms,
            _ => out.push(*span),
        }
    }
    out
}

fn other(ctx: &mut Ctx, audio: &[f32], speech: &[Span], language: &str) -> Result<Vec<TimedText>> {
    let engine = ctx.engine;
    let model = engine.model_file("qwen3-asr", 0)?;
    let runtime = audiocpp::require(&engine.settings)?;
    let work = engine.scratch("asr")?;
    let chunks = work.join("pieces");
    fs::create_dir_all(&chunks)?;
    let pieces = pieces(speech);
    let at = |ms: u64| ((ms as f64 * f64::from(RATE) / 1000.0) as usize).min(audio.len());
    for (index, piece) in pieces.iter().enumerate() {
        write_wav(&chunks.join(format!("{:04}.wav", index + 1)), RATE, &audio[at(piece.start_ms)..at(piece.end_ms)])?;
    }
    if pieces.is_empty() {
        return Ok(Vec::new());
    }
    let backend = audiocpp::backend(&engine.settings, ctx.hardware, 4.0, false);
    ctx.say(&format!("Qwen3-ASR บน {} / on {}", backend.label(), backend.label()));
    let mut args: Vec<String> = ["--task", "asr", "--family", "qwen3_asr", "--model"].map(String::from).to_vec();
    args.push(model.display().to_string());
    args.extend(backend.args());
    args.extend(["--threads".into(), engine.threads().to_string()]);
    args.extend(["--request-option".into(), "audio_chunk_mode=none".into()]);
    if !language.is_empty() && language != "auto" {
        args.extend(["--request-option".into(), format!("language={language}")]);
    }
    args.extend(["--batch-audio-dir".into(), chunks.display().to_string(), "--out-dir".into(), work.join("out").display().to_string()]);
    let printed = work.join("stdout.txt");
    let cancelled = ctx.cancelled;
    audiocpp::run_cli(&runtime, &args, &work.join("asr.log"), Some(&printed), Duration::from_secs(6 * 3600), &mut || cancelled())?;
    let texts = parse_batch(&fs::read_to_string(&printed)?);
    let mut lines = Vec::new();
    for (index, piece) in pieces.iter().enumerate() {
        if let Some(text) = texts.get(&format!("{:04}", index + 1)) {
            lines.extend(subtitle::split(text, piece.start_ms, piece.end_ms, 42));
        }
    }
    let _ = fs::remove_dir_all(&work);
    Ok(lines)
}

/// `request_id=0001` … `text_output=words` pairs from the CLI's output.
pub(crate) fn parse_batch(printed: &str) -> std::collections::HashMap<String, String> {
    let mut out = std::collections::HashMap::new();
    let mut id = String::new();
    for line in printed.lines() {
        if let Some(found) = line.strip_prefix("request_id=") {
            id = found.trim().to_string();
        } else if let Some(text) = line.strip_prefix("text_output=") {
            out.insert(id.clone(), text.trim().to_string());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_output_is_read_per_request() {
        let printed = "family=qwen3_asr\nrequest_id=0001\n[TIMING] x\ntext_output=hello there\nrequest_id=0002\ntext_output=สวัสดี\n";
        let texts = parse_batch(printed);
        assert_eq!(texts["0001"], "hello there");
        assert_eq!(texts["0002"], "สวัสดี");
    }

    #[test]
    fn pieces_join_short_spans_and_cut_long_ones() {
        let speech = [Span { start_ms: 0, end_ms: 4000 }, Span { start_ms: 4100, end_ms: 9000 }, Span { start_ms: 9800, end_ms: 12_000 }, Span { start_ms: 20_000, end_ms: 80_000 }];
        let found = pieces(&speech);
        assert_eq!(found[0], Span { start_ms: 0, end_ms: 9000 });
        assert_eq!(found[1], Span { start_ms: 9800, end_ms: 12_000 });
        assert!(found[1..].iter().all(|p| p.end_ms - p.start_ms <= PIECE_MS));
        assert_eq!(found.last().unwrap().end_ms, 80_000);
    }
}
