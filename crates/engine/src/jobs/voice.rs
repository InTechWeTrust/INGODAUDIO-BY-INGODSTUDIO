// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! Character voices. A voice is designed from words (VoxCPM2: the description in brackets in front
//! of the text, never `--instruct`, which audio.cpp ignores) or copied from a recording the person
//! may use. Lines are said with the master voice by Drama-3 Thai (Thai, NVIDIA, terms accepted) or
//! VoxCPM2 (any language, CPU or GPU). Every Thai line is heard back by OpenThai and remade (up to
//! two more seeds) when the words are wrong; every line's voice is compared with the master by CAM++.

use super::{Ctx, similarity};
use crate::{Engine, audiocpp, models, words};
use anyhow::{Context, Result, bail, ensure};
use ingodaudio_analysis::{audio::resample, decode, speaker::{Speaker, cosine}, write_wav};
use ingodaudio_contracts::{Consent, DramaEdition, Generator, SoundCard};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    time::Duration,
};

/// Words heard back must match this much, or the line is made again.
const GOOD_WORDS: f32 = 0.85;
const TRIES: u64 = 3;

/// Character by id or name; made when it does not exist yet.
fn character(engine: &Engine, key: &str) -> Result<String> {
    let library = engine.library()?;
    match library.character(key) {
        Ok((c, _)) => Ok(c.id),
        Err(_) => Ok(library.create_character(key, "")?.id),
    }
}

pub fn design(ctx: &mut Ctx, who: &str, label: &str, description: &str, sample: &str, seed: Option<u64>) -> Result<Vec<PathBuf>> {
    let engine = ctx.engine;
    let id = character(engine, who)?;
    ensure!(!sample.trim().is_empty(), "ต้องมีประโยคตัวอย่าง / a sample line is needed");
    let style = words::english(description);
    ctx.say(&format!("ออกแบบเสียง: {style} / designing the voice"));
    let work = engine.scratch("design")?;
    let mut vox = VoxCpm::start(ctx, &work)?;
    let (samples, rate, seed, heard) = best_of(ctx, sample, seed.unwrap_or(1234), |text, seed| vox.say(text, &style, None, seed))?;
    drop(vox);
    let wav = work.join("voice.wav");
    write_wav(&wav, rate, &samples)?;
    let card = SoundCard {
        title: format!("{who} {label}"),
        language: if words::is_thai(sample) { "th".into() } else { String::new() },
        generator: Some(Generator { model: "voxcpm2".into(), license: "Apache-2.0".into(), prompt: style.clone(), seed: Some(seed), ai: true, ..Default::default() }),
        consent: Some(Consent { owner: "designed voice / เสียงที่ออกแบบจากคำบรรยาย".into(), recorded: ingodaudio_library::now(), note: String::new() }),
        tags: heard.map(|h| vec![format!("text_match={h:.2}")]).unwrap_or_default(),
        ..Default::default()
    };
    let voice = engine.library()?.add_voice(&id, label, &wav, sample, card)?;
    let _ = std::fs::remove_dir_all(&work);
    Ok(vec![PathBuf::from(voice.file)])
}

pub fn clone(ctx: &mut Ctx, who: &str, label: &str, file: &Path, ref_text: &str, owner: &str) -> Result<Vec<PathBuf>> {
    let engine = ctx.engine;
    ensure!(!owner.trim().is_empty(), "ต้องระบุเจ้าของเสียงที่ยินยอม / say whose voice it is (with their consent)");
    ensure!(!ref_text.trim().is_empty(), "ต้องพิมพ์คำที่พูดในไฟล์ / type the words said in the recording");
    let id = character(engine, who)?;
    ctx.say("เตรียมเสียงต้นแบบ / preparing the recording");
    let audio = decode(&engine.ffmpeg(), file, 44_100)?;
    let seconds = audio.len() as f64 / 44_100.0;
    ensure!((3.0..=60.0).contains(&seconds), "เสียงต้นแบบควรยาว 3–60 วินาที (ไฟล์นี้ {seconds:.1} วินาที) / use 3–60 s of speech");
    let work = engine.scratch("clone")?;
    let wav = work.join("voice.wav");
    write_wav(&wav, 44_100, &audio)?;
    let card = SoundCard {
        title: format!("{who} {label}"),
        language: if words::is_thai(ref_text) { "th".into() } else { String::new() },
        consent: Some(Consent { owner: owner.trim().into(), recorded: ingodaudio_library::now(), note: format!("from {}", file.display()) }),
        ..Default::default()
    };
    let voice = engine.library()?.add_voice(&id, label, &wav, ref_text, card)?;
    let _ = std::fs::remove_dir_all(&work);
    Ok(vec![PathBuf::from(voice.file)])
}

pub fn speak(ctx: &mut Ctx, who: &str, label: Option<&str>, lines: &[String], choice: &str) -> Result<Vec<PathBuf>> {
    let engine = ctx.engine;
    let library = engine.library()?;
    let (info, _) = library.character(who)?;
    let voice = library.voice(&info.id, label)?;
    let lines: Vec<String> = lines.iter().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    ensure!(!lines.is_empty(), "ไม่มีบทให้พูด / no lines to say");
    let thai = lines.iter().all(|l| words::is_thai(l));
    let use_drama = match choice {
        "drama3" => {
            drama_ready(engine)?;
            true
        }
        "voxcpm2" => false,
        _ => thai && drama_ready(engine).is_ok(),
    };
    let work = engine.scratch("speak")?;
    let master = PathBuf::from(&voice.file);
    let mut made: Vec<(String, PathBuf, u64, Option<f32>)> = Vec::new();
    let (model_id, license) = if use_drama {
        ctx.say("พูดบทด้วย Drama-3 Thai / speaking with Drama-3 Thai");
        let mut drama = Drama::start(ctx, &work)?;
        for (index, line) in lines.iter().enumerate() {
            ctx.say(&format!("บรรทัด {}/{} / line {}", index + 1, lines.len(), index + 1));
            let (samples, rate, seed, heard) = best_of(ctx, line, 42 + index as u64 * 7, |text, seed| drama.say(text, &master, &voice.ref_text, seed))?;
            let wav = work.join(format!("line-{index:04}.wav"));
            write_wav(&wav, rate, &samples)?;
            made.push((line.clone(), wav, seed, heard));
        }
        (format!("drama3-thai-{}", edition_name(engine)), "Fish Audio Community License 1.0 · Built with Fish Audio")
    } else {
        ctx.say("พูดบทด้วย VoxCPM2 / speaking with VoxCPM2");
        let mut vox = VoxCpm::start(ctx, &work)?;
        for (index, line) in lines.iter().enumerate() {
            ctx.say(&format!("บรรทัด {}/{} / line {}", index + 1, lines.len(), index + 1));
            let (samples, rate, seed, heard) = best_of(ctx, line, 1234 + index as u64 * 7, |text, seed| vox.say(text, "", Some(&master), seed))?;
            let wav = work.join(format!("line-{index:04}.wav"));
            write_wav(&wav, rate, &samples)?;
            made.push((line.clone(), wav, seed, heard));
        }
        ("voxcpm2".to_string(), "Apache-2.0")
    };
    // Does each line still sound like the master?
    let mut matches: Vec<Option<f32>> = vec![None; made.len()];
    if models::installed(engine, "campp") {
        ctx.say("เทียบเสียงกับ Master (CAM++) / comparing with the master");
        let mut model = Speaker::load(&engine.model_file("campp", 0)?, engine.threads())?;
        let master_print = model.print(&decode(&engine.ffmpeg(), &master, 16_000)?)?;
        for (slot, (_, wav, _, _)) in matches.iter_mut().zip(&made) {
            if let Ok(print) = model.print(&decode(&engine.ffmpeg(), wav, 16_000)?) {
                *slot = Some(cosine(&print, &master_print));
            }
        }
    }
    let mut out = Vec::new();
    for ((text, wav, seed, heard), voice_match) in made.into_iter().zip(matches) {
        let mut tags = Vec::new();
        if let Some(h) = heard {
            tags.push(format!("text_match={h:.2}"));
        }
        if let Some(m) = voice_match {
            tags.push(format!("voice_match={m:.2}"));
        }
        let card = SoundCard {
            title: text.chars().take(40).collect(),
            voice: Some(voice.label.clone()),
            text: text.clone(),
            language: if words::is_thai(&text) { "th".into() } else { String::new() },
            generator: Some(Generator { model: model_id.clone(), license: license.into(), seed: Some(seed), ai: true, ..Default::default() }),
            consent: voice.card.consent.clone(),
            tags,
            ..Default::default()
        };
        let entry = library.add_line(&info.id, &wav, card)?;
        out.push(PathBuf::from(entry.path));
    }
    let _ = std::fs::remove_dir_all(&work);
    ctx.say(&format!("เสร็จ {} บรรทัด / done", out.len()));
    Ok(out)
}

/// Make a line, hear it back (Thai, with OpenThai), and keep the best of up to [`TRIES`] seeds.
fn best_of(
    ctx: &mut Ctx,
    text: &str,
    first_seed: u64,
    mut say: impl FnMut(&str, u64) -> Result<(Vec<f32>, u32)>,
) -> Result<(Vec<f32>, u32, u64, Option<f32>)> {
    let engine = ctx.engine;
    let mut checker = if words::is_thai(text) && models::installed(engine, "openthai-edge") {
        let dir = engine.model_file("openthai-edge", 0)?.parent().context("OpenThai folder")?.to_path_buf();
        Some(ingod_asr::openthai::OpenThai::load(&dir, engine.threads())?)
    } else {
        None
    };
    let mut best: Option<(Vec<f32>, u32, u64, Option<f32>)> = None;
    for attempt in 0..TRIES {
        ctx.check()?;
        let seed = first_seed + attempt * 101;
        let (samples, rate) = say(text, seed)?;
        ensure!(samples.len() > rate as usize / 10, "โมเดลไม่ได้ส่งเสียงกลับมา / the model returned no voice");
        let Some(model) = checker.as_mut() else { return Ok((samples, rate, seed, None)) };
        let heard = model.hear(&resample(&samples, rate, 16_000))?.text;
        let score = similarity(text, &heard);
        if best.as_ref().is_none_or(|b| b.3.unwrap_or(0.0) < score) {
            best = Some((samples, rate, seed, Some(score)));
        }
        if score >= GOOD_WORDS {
            break;
        }
        ctx.say(&format!("คำไม่ตรง ({score:.2}) ทำใหม่ / words off, trying another seed"));
    }
    best.context("no take")
}

/// VoxCPM2 held in audio.cpp's server for a batch of lines.
struct VoxCpm {
    server: audiocpp::Server,
    client: reqwest::blocking::Client,
}

impl VoxCpm {
    fn start(ctx: &mut Ctx, work: &Path) -> Result<Self> {
        let engine = ctx.engine;
        let model = engine.model_file("voxcpm2", 0)?;
        let runtime = audiocpp::require(&engine.settings)?;
        let backend = audiocpp::backend(&engine.settings, ctx.hardware, 4.0, false);
        ctx.say(&format!("โหลด VoxCPM2 บน {} / loading VoxCPM2", backend.label()));
        let mut args: Vec<String> = ["--family", "voxcpm2", "--model-id", "voxcpm2", "--task", "tts", "--mode", "offline"].map(String::from).to_vec();
        args.extend(["--threads".into(), engine.threads().to_string(), "--busy-timeout-ms".into(), "1800000".into()]);
        args.extend(backend.args());
        let server = audiocpp::Server::start(&runtime.join(audiocpp::SERVER), &model, &args, &work.join("voxcpm2.log"), Duration::from_secs(180))?;
        Ok(Self { server, client: reqwest::blocking::Client::builder().timeout(Duration::from_secs(1800)).build()? })
    }

    fn say(&mut self, text: &str, style: &str, reference: Option<&Path>, seed: u64) -> Result<(Vec<f32>, u32)> {
        let reply = self.client.post(format!("{}/v1/audio/speech", self.server.base)).json(&voxcpm_request(text, style, reference, seed)).send()?;
        let status = reply.status();
        let bytes = reply.bytes()?;
        ensure!(status.is_success(), "VoxCPM2 HTTP {status}: {} {}", String::from_utf8_lossy(&bytes).chars().take(200).collect::<String>(), audiocpp::last_line(&self.server.log));
        let (rate, samples) = pcm(&bytes)?;
        Ok((samples, rate.context("VoxCPM2 sent sound without a WAV header")?))
    }
}

/// The app's VoxCPM2 settings (10 steps, guidance 2.0), the description in brackets in front.
fn voxcpm_request(text: &str, style: &str, reference: Option<&Path>, seed: u64) -> Value {
    let style = style.trim();
    let input = if style.is_empty() { text.to_string() } else { format!("({style}){text}") };
    let mut body = json!({
        "model": "voxcpm2",
        "input": input,
        "seed": seed,
        "options": {"num_inference_steps": "10", "guidance_scale": "2.0"},
    });
    if let Some(reference) = reference {
        body["voice_ref"] = json!(reference.to_string_lossy().replace('\\', "/"));
    }
    body
}

fn edition_name(engine: &Engine) -> &'static str {
    match engine.settings.drama_edition {
        DramaEdition::AnyGpu => "anygpu",
        DramaEdition::Max => "max",
    }
}

/// Drama-3 can speak: terms accepted, the picked edition and the runtime are in place, and there
/// is an NVIDIA GPU.
pub(crate) fn drama_ready(engine: &Engine) -> Result<(PathBuf, PathBuf)> {
    ensure!(
        engine.settings.accepted.drama3.is_some(),
        "ยังไม่ได้ยอมรับเงื่อนไข Drama-3 (⚙ ตั้งค่า) / accept the Drama-3 terms in Settings first"
    );
    let id = format!("drama3-thai-{}", edition_name(engine));
    let model = engine.model_file(&id, 0)?;
    let server = engine.model_file("drama3-runtime", 0)?;
    let nvidia = crate::hardware::detect(&engine.settings).gpus.iter().any(|g| g.vendor == "NVIDIA");
    if !nvidia {
        bail!("Drama-3 ต้องใช้การ์ด NVIDIA / Drama-3 needs an NVIDIA GPU");
    }
    Ok((model, server))
}

/// Drama-3 Thai in SanookAi's audio.cpp V4 runtime (CUDA), streaming each line.
struct Drama {
    server: audiocpp::Server,
    client: reqwest::blocking::Client,
}

impl Drama {
    fn start(ctx: &mut Ctx, work: &Path) -> Result<Self> {
        let (model, server) = drama_ready(ctx.engine)?;
        ctx.say("โหลด Drama-3 Thai / loading Drama-3 Thai");
        let args: Vec<String> = ["--family", "fish_drama3", "--model-id", "drama-3", "--task", "clon", "--mode", "streaming", "--backend", "cuda", "--busy-timeout-ms", "600000"]
            .map(String::from)
            .to_vec();
        let server = audiocpp::Server::start(&server, &model, &args, &work.join("drama3.log"), Duration::from_secs(300))?;
        Ok(Self { server, client: reqwest::blocking::Client::builder().timeout(Duration::from_secs(900)).build()? })
    }

    fn say(&mut self, text: &str, reference: &Path, reference_text: &str, seed: u64) -> Result<(Vec<f32>, u32)> {
        let reference = json!([{ "text": reference_text, "audio_path": reference.to_string_lossy().replace('\\', "/") }]);
        let tokens = (text.chars().count() * 4).max(960);
        let body = json!({
            "model": "drama-3",
            "stream_format": "sse",
            "out_format": "pcm16",
            "request": {"text": text, "options": {
                "multi_reference_cond": reference.to_string(),
                "temperature": "0.7", "top_p": "0.9", "top_k": "4097",
                "seed": seed.to_string(),
                "max_tokens": tokens.to_string(),
                "text_chunk_size": "2000",
            }},
        });
        let reply = self.client.post(format!("{}/v1/tasks/stream", self.server.base)).json(&body).send()?;
        let status = reply.status();
        ensure!(status.is_success(), "Drama-3 HTTP {status}: {}", audiocpp::last_line(&self.server.log));
        let mut samples = Vec::new();
        let mut rate = 44_100_u32;
        for text in BufReader::new(reply).lines() {
            let text = text?;
            let Some(data) = text.strip_prefix("data:").map(str::trim) else { continue };
            if !data.starts_with('{') {
                continue;
            }
            let event: Value = serde_json::from_str(data)?;
            let kind = event["type"].as_str().unwrap_or_default();
            if kind.contains("error") || !event["error"].is_null() {
                bail!("Drama-3: {}", event["error"].to_string().chars().take(300).collect::<String>());
            }
            let audio = &event["event"]["audio"];
            if let Some(encoded) = audio["data"].as_str().or(audio.as_str()) {
                if let Some(found) = audio["sample_rate"].as_u64() {
                    rate = u32::try_from(found)?;
                }
                let (found, part) = pcm(&base64(encoded)?)?;
                if let Some(found) = found {
                    rate = found;
                }
                samples.extend(part);
            }
            if kind == "task.stream.done" {
                break;
            }
        }
        Ok((samples, rate))
    }
}

/// Samples of a WAV (with its rate) or of raw 16-bit PCM (rate unknown).
fn pcm(bytes: &[u8]) -> Result<(Option<u32>, Vec<f32>)> {
    if bytes.starts_with(b"RIFF") {
        let mut reader = hound::WavReader::new(std::io::Cursor::new(bytes))?;
        let spec = reader.spec();
        let channels = usize::from(spec.channels.max(1));
        let data: Vec<f32> = match spec.sample_format {
            hound::SampleFormat::Float => reader.samples::<f32>().collect::<Result<_, _>>()?,
            hound::SampleFormat::Int => {
                let scale = (1_i64 << (spec.bits_per_sample - 1)) as f32;
                reader.samples::<i32>().map(|v| v.map(|v| v as f32 / scale)).collect::<Result<_, _>>()?
            }
        };
        let mono = data.chunks(channels).map(|frame| frame.iter().sum::<f32>() / channels as f32).collect();
        return Ok((Some(spec.sample_rate), mono));
    }
    Ok((None, bytes.as_chunks::<2>().0.iter().map(|p| f32::from(i16::from_le_bytes(*p)) / 32768.0).collect()))
}

fn base64(text: &str) -> Result<Vec<u8>> {
    let value = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        } as u32)
    };
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut buffer, mut bits) = (0_u32, 0);
    for c in text.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=') {
        buffer = (buffer << 6) | value(c).context("bad base64")?;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voxcpm_puts_the_description_in_brackets() {
        let body = voxcpm_request("สวัสดี", "warm", Some(Path::new(r"C:\v\a.wav")), 7);
        assert_eq!(body["input"], "(warm)สวัสดี");
        assert_eq!(body["voice_ref"], "C:/v/a.wav");
        assert!(voxcpm_request("hi", "", None, 1).get("voice_ref").is_none());
        assert_eq!(voxcpm_request("hi", "", None, 1)["input"], "hi");
    }

    #[test]
    fn base64_and_pcm() {
        assert_eq!(base64("aGVsbG8=").unwrap(), b"hello");
        let (rate, samples) = pcm(&[0, 64, 0, 192]).unwrap();
        assert!(rate.is_none());
        assert_eq!(samples, vec![0.5, -0.5]);
    }
}
