// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! Subtitles out: SRT, WebVTT, plain text with speakers, and lines split to a readable width.

use ingodaudio_contracts::TimedText;

fn clock(ms: u64, separator: char) -> String {
    format!("{:02}:{:02}:{:02}{separator}{:03}", ms / 3_600_000, (ms / 60_000) % 60, (ms / 1000) % 60, ms % 1000)
}

pub fn srt(lines: &[TimedText]) -> String {
    let mut out = String::new();
    for (n, line) in lines.iter().enumerate() {
        out.push_str(&format!("{}\n{} --> {}\n{}\n\n", n + 1, clock(line.start_ms, ','), clock(line.end_ms, ','), line.text.trim()));
    }
    out
}

pub fn vtt(lines: &[TimedText]) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for line in lines {
        let voice = line.speaker.as_ref().map_or(String::new(), |s| format!("<v {s}>"));
        out.push_str(&format!("{} --> {}\n{voice}{}\n\n", clock(line.start_ms, '.'), clock(line.end_ms, '.'), line.text.trim()));
    }
    out
}

/// `[00:01.2] S1: words`, one line each.
pub fn text(lines: &[TimedText]) -> String {
    lines
        .iter()
        .map(|line| {
            let who = line.speaker.as_ref().map_or(String::new(), |s| format!("{s}: "));
            format!("[{:02}:{:04.1}] {who}{}", line.start_ms / 60_000, (line.start_ms % 60_000) as f64 / 1000.0, line.text.trim())
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

/// Split a chunk of text heard between `start_ms` and `end_ms` into lines of at most `width`
/// shown characters, at spaces when there are any, timing each by its share of the letters.
pub fn split(text: &str, start_ms: u64, end_ms: u64, width: usize) -> Vec<TimedText> {
    let text = text.trim();
    if text.is_empty() {
        return Vec::new();
    }
    let mut pieces: Vec<String> = Vec::new();
    let mut current = String::new();
    let words: Vec<&str> = if text.contains(' ') { text.split(' ').collect() } else { vec![text] };
    for word in words {
        let mut word = word.to_string();
        // A long run with no spaces (Thai, Chinese, Japanese) is cut by characters.
        while ingod_asr::cues::shown(&word) > width {
            let cut: String = word.chars().take(width).collect();
            if !current.is_empty() {
                pieces.push(std::mem::take(&mut current));
            }
            pieces.push(cut.clone());
            word = word[cut.len()..].to_string();
        }
        let joined = if current.is_empty() { word.clone() } else { format!("{current} {word}") };
        if ingod_asr::cues::shown(&joined) > width && !current.is_empty() {
            pieces.push(std::mem::replace(&mut current, word));
        } else {
            current = joined;
        }
    }
    if !current.is_empty() {
        pieces.push(current);
    }
    let total: usize = pieces.iter().map(|p| p.chars().count().max(1)).sum();
    let span = end_ms.saturating_sub(start_ms) as f64;
    let mut at = start_ms as f64;
    pieces
        .into_iter()
        .map(|piece| {
            let length = span * piece.chars().count().max(1) as f64 / total as f64;
            let line = TimedText { start_ms: at.round() as u64, end_ms: (at + length).round() as u64, text: piece, speaker: None };
            at += length;
            line
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srt_and_vtt_clocks() {
        let lines = vec![TimedText { start_ms: 1_234, end_ms: 62_005, text: "สวัสดี".into(), speaker: Some("S1".into()) }];
        assert!(srt(&lines).contains("00:00:01,234 --> 00:01:02,005\nสวัสดี"));
        assert!(vtt(&lines).contains("00:00:01.234 --> 00:01:02.005\n<v S1>สวัสดี"));
        assert!(text(&lines).starts_with("[00:01.2] S1: สวัสดี"));
    }

    #[test]
    fn split_keeps_time_and_width() {
        let lines = split("the quick brown fox jumps over the lazy dog again and again", 0, 6000, 20);
        assert!(lines.len() >= 3);
        assert!(lines.iter().all(|l| l.text.chars().count() <= 20));
        assert_eq!(lines.last().unwrap().end_ms, 6000);
        let thai = split("ข้าบอกเจ้าแล้วว่าอย่าไปยุ่งกับเรื่องนี้มันอันตรายเกินไปนะ", 1000, 4000, 16);
        assert!(thai.len() >= 2);
        assert_eq!(thai[0].start_ms, 1000);
    }
}
