// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! The analysis as markers for editors: CSV (any tool), an EDL that DaVinci Resolve imports as
//! timeline markers, and the JSON INGODVDO reads to cut on beats and place effects on hits.

use ingodaudio_contracts::Analysis;
use serde_json::{Value, json};

/// One marker: time, kind (`beat`, `downbeat`, `onset`, `speaker`, `line`) and a note.
#[derive(Clone, Debug, PartialEq)]
pub struct Marker {
    pub ms: u64,
    pub kind: &'static str,
    pub note: String,
}

pub fn list(analysis: &Analysis) -> Vec<Marker> {
    let mut out: Vec<Marker> = Vec::new();
    for &ms in &analysis.beats {
        let down = analysis.downbeats.binary_search(&ms).is_ok();
        out.push(Marker { ms, kind: if down { "downbeat" } else { "beat" }, note: String::new() });
    }
    out.extend(analysis.onsets.iter().map(|&ms| Marker { ms, kind: "onset", note: String::new() }));
    for turn in &analysis.speakers {
        let who = turn.character.clone().unwrap_or_else(|| turn.speaker.clone());
        out.push(Marker { ms: turn.start_ms, kind: "speaker", note: who });
    }
    out.extend(analysis.lines.iter().map(|line| Marker { ms: line.start_ms, kind: "line", note: line.text.clone() }));
    out.sort_by(|a, b| a.ms.cmp(&b.ms).then(a.kind.cmp(b.kind)));
    out
}

pub fn csv(analysis: &Analysis) -> String {
    let mut out = String::from("time_s,kind,note\n");
    for m in list(analysis) {
        let note = m.note.replace('"', "\"\"");
        out.push_str(&format!("{:.3},{},\"{}\"\n", m.ms as f64 / 1000.0, m.kind, note));
    }
    out
}

/// A CMX 3600 EDL with one marker per event, at `fps` frames a second. Resolve: Timeline →
/// Import → Timeline Markers from EDL.
pub fn edl(analysis: &Analysis, title: &str, fps: u32) -> String {
    let fps = fps.max(1);
    let tc = |ms: u64| {
        let frames = ms * u64::from(fps) / 1000;
        let f = frames % u64::from(fps);
        let s = frames / u64::from(fps);
        format!("{:02}:{:02}:{:02}:{:02}", s / 3600 + 1, (s / 60) % 60, s % 60, f)
    };
    let colour = |kind: &str| match kind {
        "downbeat" => "ResolveColorRed",
        "beat" => "ResolveColorBlue",
        "onset" => "ResolveColorYellow",
        "speaker" => "ResolveColorGreen",
        _ => "ResolveColorPurple",
    };
    let mut out = format!("TITLE: {title}\nFCM: NON-DROP FRAME\n\n");
    for (n, m) in list(analysis).iter().enumerate() {
        let start = tc(m.ms);
        let end = tc(m.ms + 1000 / u64::from(fps));
        let note = if m.note.is_empty() { m.kind.to_string() } else { format!("{} {}", m.kind, m.note.replace('\n', " ")) };
        out.push_str(&format!(
            "{:03}  001      V     C        {start} {end} {start} {end}  \n |C:{} |M:{} |D:1\n\n",
            n + 1,
            colour(m.kind),
            note
        ));
    }
    out
}

/// The markers INGODVDO reads (`ingodaudio-markers`, seconds).
pub fn vdo(analysis: &Analysis, source: &str) -> Value {
    let s = |v: &[u64]| v.iter().map(|ms| *ms as f64 / 1000.0).collect::<Vec<_>>();
    json!({
        "format": "ingodaudio-markers",
        "version": 1,
        "source": source,
        "duration_s": analysis.duration_ms as f64 / 1000.0,
        "bpm": analysis.bpm,
        "meter": analysis.meter,
        "beats_s": s(&analysis.beats),
        "downbeats_s": s(&analysis.downbeats),
        "onsets_s": s(&analysis.onsets),
        "speakers": analysis.speakers.iter().map(|t| json!({
            "start_s": t.start_ms as f64 / 1000.0, "end_s": t.end_ms as f64 / 1000.0,
            "speaker": t.speaker, "character": t.character,
        })).collect::<Vec<_>>(),
        "lines": analysis.lines.iter().map(|l| json!({
            "start_s": l.start_ms as f64 / 1000.0, "end_s": l.end_ms as f64 / 1000.0,
            "text": l.text, "speaker": l.speaker,
        })).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers_are_sorted_and_edl_has_timecode() {
        let analysis = Analysis { beats: vec![500, 1000], downbeats: vec![500], onsets: vec![750], duration_ms: 2000, ..Default::default() };
        let kinds: Vec<_> = list(&analysis).iter().map(|m| m.kind).collect();
        assert_eq!(kinds, ["downbeat", "onset", "beat"]);
        let edl = edl(&analysis, "test", 25);
        assert!(edl.contains("01:00:00:12"), "{edl}");
        assert!(csv(&analysis).contains("0.750,onset"));
        assert_eq!(vdo(&analysis, "a.wav")["beats_s"][1], 1.0);
    }
}
