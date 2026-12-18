// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! Everything the timeline strip shows: speech (Silero VAD), speakers (CAM++), beats, downbeats,
//! BPM and meter (Beat This!), and hits (spectral flux). Written as `<name>.analysis.json` and as
//! markers (CSV, Resolve EDL, INGODVDO JSON); a library sound also gets it in its card.

use super::{Ctx, stem};
use crate::{Engine, models};
use anyhow::Result;
use ingodaudio_analysis::{beat::BeatThis, decode, markers, ms, onset, speaker::{Known, Speaker}, vad};
use ingodaudio_contracts::{SoundKind, Analysis, SoundCard, Span};
use std::{fs, path::{Path, PathBuf}};

/// Speech spans of 16 kHz sound: Silero VAD when installed, else the whole sound.
pub(crate) fn speech_spans(engine: &Engine, audio: &[f32]) -> Result<Vec<Span>> {
    if models::installed(engine, "silero-vad") {
        let mut model = vad::Vad::load(&engine.model_file("silero-vad", 0)?)?;
        return model.speech(audio, vad::Options::default());
    }
    Ok(vec![Span { start_ms: 0, end_ms: ms(audio.len(), 16_000) }])
}

/// The voice print of every character's master, to name speakers.
pub(crate) fn known_voices(engine: &Engine, model: &mut Speaker) -> Result<Vec<Known>> {
    let library = engine.library()?;
    let mut known = Vec::new();
    for (character, _) in library.characters()? {
        if let Ok(voice) = library.voice(&character.id, None) {
            let audio = decode(&engine.ffmpeg(), Path::new(&voice.file), 16_000)?;
            if let Ok(print) = model.print(&audio) {
                known.push(Known { character: character.name.clone(), print });
            }
        }
    }
    Ok(known)
}

/// `speakers` is off for music: singing voices are not speakers.
pub fn analyze(ctx: &mut Ctx, file: &Path, speakers: bool) -> Result<(Vec<PathBuf>, Analysis)> {
    // Songs, BGM and effects in the library: no speakers, whoever asks.
    let music = ingodaudio_library::read_json::<SoundCard>(&file.with_extension("json"))
        .is_ok_and(|card| matches!(card.kind, SoundKind::Song | SoundKind::Bgm | SoundKind::Sfx));
    let speakers = speakers && !music;
    let engine = ctx.engine;
    ctx.say("อ่านไฟล์ / reading the file");
    let music = decode(&engine.ffmpeg(), file, 22_050)?;
    let mut analysis = Analysis { duration_ms: ms(music.len(), 22_050), ..Default::default() };
    if models::installed(engine, "beat-this") {
        ctx.say("จับ beat (Beat This!) / beats");
        let found = BeatThis::load(&engine.model_file("beat-this", 0)?, engine.threads())?.beats(&music)?;
        analysis.beats = found.beats_ms;
        analysis.downbeats = found.downbeats_ms;
        analysis.bpm = found.bpm;
        analysis.meter = found.meter;
    }
    ctx.check()?;
    ctx.say("จับจุดกระแทก / hits");
    analysis.onsets = onset::onsets(&music, 22_050, 0.5);
    drop(music);
    let speech_audio = decode(&engine.ffmpeg(), file, 16_000)?;
    analysis.speech = speech_spans(engine, &speech_audio)?;
    let spoken: u64 = analysis.speech.iter().map(|s| s.end_ms - s.start_ms).sum();
    if speakers && spoken >= 2000 && models::installed(engine, "campp") && models::installed(engine, "silero-vad") {
        ctx.say("แยกผู้พูด (CAM++) / speakers");
        let mut model = Speaker::load(&engine.model_file("campp", 0)?, engine.threads())?;
        let known = known_voices(engine, &mut model)?;
        analysis.speakers = model.diarize(&speech_audio, &analysis.speech, &known)?;
    }
    ctx.check()?;
    let library = engine.library()?;
    let name = stem(file);
    let out = library.root().join("analysis").join(&name);
    fs::create_dir_all(&out)?;
    let source = file.display().to_string();
    let files = [
        (out.join(format!("{name}.analysis.json")), serde_json::to_string_pretty(&analysis)?),
        (out.join(format!("{name}.markers.csv")), markers::csv(&analysis)),
        (out.join(format!("{name}.markers.edl")), markers::edl(&analysis, &name, 25)),
        (out.join(format!("{name}.markers.vdo.json")), serde_json::to_string_pretty(&markers::vdo(&analysis, &source))?),
    ];
    for (path, text) in &files {
        fs::write(path, text)?;
    }
    // A library sound keeps its analysis in its card.
    let card_file = file.with_extension("json");
    if file.starts_with(library.root())
        && let Ok(mut card) = ingodaudio_library::read_json::<SoundCard>(&card_file)
    {
        card.analysis = Some(analysis.clone());
        library.update_card(file, &card)?;
    }
    let summary = match analysis.bpm {
        Some(bpm) => format!("BPM {bpm:.1} · {} beats · {} hits · {} speakers", analysis.beats.len(), analysis.onsets.len(), count_speakers(&analysis)),
        None => format!("{} hits · {} speakers", analysis.onsets.len(), count_speakers(&analysis)),
    };
    ctx.say(&summary);
    Ok((files.into_iter().map(|(path, _)| path).collect(), analysis))
}

fn count_speakers(analysis: &Analysis) -> usize {
    let mut names: Vec<&str> = analysis.speakers.iter().map(|t| t.speaker.as_str()).collect();
    names.sort();
    names.dedup();
    names.len()
}
