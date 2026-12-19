// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! The data INGODAUDIO writes to disk and sends to its window. Every type here is plain serde so the
//! Yew window (wasm), the CLI and other apps (INGODVDO, scripts) read the same JSON.
//!
//! The Sound Library is folders: every sound file has a card beside it (`name.wav` + `name.json`),
//! every character has `character.json`, and the library root has `library-index.json` that lists
//! everything for apps that only want to read.

pub mod brain;

pub use brain::{AccountModel, BrainProvider, BrainSettings, ChatgptAccount, DeviceCode, Effort};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Version of the library files. A reader refuses a newer major format.
pub const LIBRARY_FORMAT: u32 = 1;
pub const APP_NAME: &str = "INGODAUDIO";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// What a sound file is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SoundKind {
    /// A character's voice master (the voice every line of that character copies).
    Voice,
    /// A spoken line of a character.
    Line,
    /// A song with vocals.
    Song,
    /// Background music without vocals.
    Bgm,
    /// A sound effect.
    Sfx,
    /// A part of another sound (speech, music, effects).
    Stem,
    /// A recording brought in from outside.
    #[default]
    Recording,
}

impl SoundKind {
    pub const ALL: [SoundKind; 7] =
        [Self::Voice, Self::Line, Self::Song, Self::Bgm, Self::Sfx, Self::Stem, Self::Recording];

    /// The library folder of sounds of this kind that do not belong to a character.
    pub fn folder(self) -> &'static str {
        match self {
            Self::Voice | Self::Line => "characters",
            Self::Song => "music",
            Self::Bgm => "bgm",
            Self::Sfx => "sfx",
            Self::Stem => "stems",
            Self::Recording => "recordings",
        }
    }
}

/// The model and settings that made a sound, so anyone can see its license and remake it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Generator {
    /// Catalog id, for example `voxcpm2` or `ace-step-xl-sft`.
    pub model: String,
    pub license: String,
    #[serde(default)]
    pub prompt: String,
    #[serde(default)]
    pub seed: Option<u64>,
    #[serde(default)]
    pub settings: Value,
    /// Marked as made by AI.
    #[serde(default = "yes")]
    pub ai: bool,
}

fn yes() -> bool {
    true
}

/// Who agreed that a voice may be copied, and when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Consent {
    /// Whose voice it is (a name, "own voice", or "designed voice" for a voice made from words).
    pub owner: String,
    /// RFC 3339 time the consent was recorded.
    pub recorded: String,
    #[serde(default)]
    pub note: String,
}

/// The card beside every sound file: `name.wav` + `name.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct SoundCard {
    pub format: u32,
    pub kind: SoundKind,
    pub title: String,
    /// The sound file's name, beside the card.
    pub file: String,
    /// Character id for voices and lines.
    #[serde(default)]
    pub character: Option<String>,
    /// Voice label (folder name under `voices`) for voices and lines.
    #[serde(default)]
    pub voice: Option<String>,
    /// True on the one voice that is the character's master.
    #[serde(default)]
    pub master: bool,
    /// The words said or sung, when there are any.
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub generator: Option<Generator>,
    #[serde(default)]
    pub consent: Option<Consent>,
    #[serde(default)]
    pub duration_s: f64,
    #[serde(default)]
    pub sample_rate: u32,
    #[serde(default)]
    pub analysis: Option<Analysis>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub created: String,
    pub app_version: String,
}

/// A character of the library.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Character {
    pub format: u32,
    /// Short id that never changes, for example `c001`.
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub note: String,
    /// The label of the master voice (a folder under `voices`), if any.
    #[serde(default)]
    pub master_voice: Option<String>,
    pub created: String,
}

/// One voice version of a character, as listed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct VoiceInfo {
    pub label: String,
    pub file: String,
    pub ref_text: String,
    pub master: bool,
    pub card: SoundCard,
}

/// A character with its voices and lines, as listed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct CharacterInfo {
    pub character: Character,
    pub dir: String,
    pub voices: Vec<VoiceInfo>,
    pub lines: Vec<SoundEntry>,
}

/// A sound file and its card, as listed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct SoundEntry {
    pub path: String,
    pub card: SoundCard,
}

/// Everything in a library, written to `library-index.json` after every change.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct LibraryIndex {
    pub format: u32,
    pub root: String,
    pub updated: String,
    pub characters: Vec<CharacterInfo>,
    pub sounds: Vec<SoundEntry>,
}

/// A stretch of time in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Span {
    pub start_ms: u64,
    pub end_ms: u64,
}

/// Words or a line with its time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct TimedText {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
    /// Speaker label of the line, when speakers were found.
    #[serde(default)]
    pub speaker: Option<String>,
}

/// Who speaks when. `speaker` is `S1`, `S2`… and `character` is set when the voice matches a
/// character's master in the library.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct SpeakerTurn {
    pub start_ms: u64,
    pub end_ms: u64,
    pub speaker: String,
    #[serde(default)]
    pub character: Option<String>,
    /// Cosine similarity to the matched character's master (0 when none matched).
    #[serde(default)]
    pub score: f32,
}

/// What the app found in a sound: speech, speakers, words, beats and hits. All times in ms.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Analysis {
    pub duration_ms: u64,
    #[serde(default)]
    pub speech: Vec<Span>,
    #[serde(default)]
    pub speakers: Vec<SpeakerTurn>,
    #[serde(default)]
    pub lines: Vec<TimedText>,
    #[serde(default)]
    pub beats: Vec<u64>,
    #[serde(default)]
    pub downbeats: Vec<u64>,
    #[serde(default)]
    pub bpm: Option<f32>,
    /// Beats per bar.
    #[serde(default)]
    pub meter: Option<u32>,
    /// Hits: where a sound starts sharply (a door, a punch, a drum).
    #[serde(default)]
    pub onsets: Vec<u64>,
}

/// The kinds of work the app does; one model family each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Task {
    Transcribe,
    Analyze,
    Voice,
    Music,
    Sfx,
    Separate,
}

/// Where a model's files come from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ModelFile {
    /// Path under the Models folder, with `/`.
    pub path: String,
    /// Direct download link; empty for files the person downloads from the model's page.
    #[serde(default)]
    pub url: String,
    pub bytes: u64,
    /// SHA-256 in hex; empty when the source publishes none.
    #[serde(default)]
    pub sha256: String,
}

/// One entry of the model catalog.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ModelEntry {
    pub id: String,
    pub name: String,
    pub task: Option<Task>,
    /// What it does, in Thai and in English.
    pub role_th: String,
    pub role_en: String,
    /// The runner: `onnx`, `audiocpp:<family>`, `drama3`.
    pub runner: String,
    pub license: String,
    pub license_url: String,
    /// The model's own page.
    pub page: String,
    pub files: Vec<ModelFile>,
    /// The person downloads it from its page and puts it in the folder (the app never downloads it).
    pub manual: bool,
    /// Terms the person must accept in Settings before it runs (`drama3`, `yue2`), if any.
    #[serde(default)]
    pub terms: Option<String>,
    pub cpu: bool,
    /// Smallest GPU memory for the GPU path, in GB (0 = CPU is fine).
    pub min_vram_gb: f32,
    /// Filled in when listed: every file is on disk.
    #[serde(default)]
    pub installed: bool,
    /// Filled in when listed: files whose size or hash is not the tested one.
    #[serde(default)]
    pub mismatched: Vec<String>,
}

/// A graphics card.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Gpu {
    pub name: String,
    pub vendor: String,
    pub vram_gb: f32,
}

/// How strong the machine is: decides model sizes and CPU or GPU.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    #[default]
    Cpu,
    /// A GPU with 4–7 GB.
    Low,
    /// 8–11 GB.
    Mid,
    /// 12 GB or more.
    High,
}

impl Tier {
    pub fn of(vram_gb: f32) -> Self {
        match vram_gb {
            v if v >= 11.5 => Self::High,
            v if v >= 7.5 => Self::Mid,
            v if v >= 3.5 => Self::Low,
            _ => Self::Cpu,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Hardware {
    pub cpu: String,
    pub cores: usize,
    pub ram_gb: f32,
    pub gpus: Vec<Gpu>,
    pub tier: Tier,
}

/// CPU, GPU or let the app choose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Device {
    #[default]
    Auto,
    Cpu,
    Gpu,
}

/// The Drama-3 Thai edition the person picked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DramaEdition {
    #[default]
    AnyGpu,
    Max,
}

/// Terms the person accepted, with the time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Accepted {
    #[serde(default)]
    pub drama3: Option<String>,
    #[serde(default)]
    pub yue2: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The shared Models folder (ASR, TTS, Audio, Runtime…), the same one INGODVDO uses.
    pub models_root: String,
    pub library_root: String,
    /// Folder with `cpu\` and `vulkan\` builds of audio.cpp; empty = `<Models>\Runtime\audio.cpp`.
    pub audiocpp_dir: String,
    /// FFmpeg; empty = `ffmpeg` on PATH.
    pub ffmpeg: String,
    pub device: Device,
    /// CPU threads for a model; 0 = choose.
    pub threads: usize,
    pub drama_edition: DramaEdition,
    pub accepted: Accepted,
    /// `th` or `en`.
    pub language: String,
    /// The local API (127.0.0.1 only) is on.
    pub api: bool,
    pub api_port: u16,
    /// GODO's brain (GPT-6-Luna, high effort, by default).
    pub brain: BrainSettings,
    /// The person's own standing instructions for GODO.
    pub godo_instructions: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            models_root: String::new(),
            library_root: String::new(),
            audiocpp_dir: String::new(),
            ffmpeg: String::new(),
            device: Device::Auto,
            threads: 0,
            drama_edition: DramaEdition::AnyGpu,
            accepted: Accepted::default(),
            language: "th".into(),
            api: false,
            api_port: 7071,
            brain: BrainSettings::default(),
            godo_instructions: String::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum JobState {
    #[default]
    Queued,
    Running,
    Done,
    Failed,
    Cancelled,
}

/// A job of the shared queue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct JobInfo {
    pub id: u64,
    pub title: String,
    /// The model it loads, so the queue runs jobs of one model together.
    pub model: String,
    pub state: JobState,
    pub message: String,
    pub outputs: Vec<String>,
    pub started: String,
    pub seconds: f64,
}

/// The request of a job, as the window or the CLI sends it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum JobRequest {
    /// Words and timed subtitles of a sound or video file, plus its analysis.
    Transcribe {
        file: String,
        /// `th`, or `auto` for any language (Qwen3-ASR).
        language: String,
        /// Find speakers and match them to library characters.
        #[serde(default = "yes")]
        speakers: bool,
        /// Known lines of the script; the subtitles follow them when given.
        #[serde(default)]
        script: Vec<String>,
        #[serde(default)]
        out_dir: String,
    },
    /// Beats, BPM, hits, speech and speakers, written into the file's card.
    Analyze { file: String },
    /// A new voice for a character, made from a description.
    DesignVoice {
        character: String,
        label: String,
        description: String,
        sample_text: String,
        #[serde(default)]
        seed: Option<u64>,
    },
    /// A voice copied from a recording the person has the right to use.
    CloneVoice {
        character: String,
        label: String,
        file: String,
        ref_text: String,
        consent_owner: String,
    },
    /// Lines said by a character with its master voice (or the named voice).
    Speak {
        character: String,
        #[serde(default)]
        voice: Option<String>,
        lines: Vec<String>,
        /// `auto`, `drama3` or `voxcpm2`.
        #[serde(default = "auto")]
        engine: String,
    },
    /// A song (with lyrics) or background music.
    Music {
        prompt: String,
        #[serde(default)]
        lyrics: String,
        duration_s: f32,
        /// `ace-step-xl-sft` or `yue2`.
        #[serde(default = "ace")]
        model: String,
        #[serde(default)]
        bgm: bool,
        #[serde(default)]
        seed: Option<u64>,
        #[serde(default)]
        title: String,
    },
    /// Sound effects.
    Sfx {
        prompt: String,
        duration_s: f32,
        /// `sa3-small-sfx` or `sa3-medium`.
        #[serde(default = "sa3_small")]
        model: String,
        #[serde(default = "one")]
        takes: u32,
        #[serde(default)]
        seed: Option<u64>,
        #[serde(default)]
        title: String,
    },
    /// Speech, music and effects split out of a sound or video (Bandit v2).
    Separate { file: String },
}

fn auto() -> String {
    "auto".into()
}
fn ace() -> String {
    "ace-step-xl-sft".into()
}
fn sa3_small() -> String {
    "sa3-small-sfx".into()
}
fn one() -> u32 {
    1
}

impl JobRequest {
    /// The catalog model this job loads first; the queue groups jobs by it.
    pub fn model(&self) -> String {
        match self {
            Self::Transcribe { language, .. } if language == "th" => "openthai-edge".into(),
            Self::Transcribe { .. } => "qwen3-asr".into(),
            Self::Analyze { .. } => "beat-this".into(),
            Self::DesignVoice { .. } | Self::CloneVoice { .. } => "voxcpm2".into(),
            Self::Speak { engine, .. } if engine == "drama3" => "drama3-thai".into(),
            Self::Speak { .. } => "voxcpm2".into(),
            Self::Music { model, .. } => model.clone(),
            Self::Sfx { model, .. } => model.clone(),
            Self::Separate { .. } => "bandit-v2".into(),
        }
    }

    pub fn title(&self) -> String {
        let name = |path: &str| path.rsplit(['/', '\\']).next().unwrap_or(path).to_string();
        match self {
            Self::Transcribe { file, .. } => format!("ถอดเสียง · {}", name(file)),
            Self::Analyze { file } => format!("วิเคราะห์ · {}", name(file)),
            Self::DesignVoice { character, label, .. } => format!("ออกแบบเสียง · {character} {label}"),
            Self::CloneVoice { character, label, .. } => format!("โคลนเสียง · {character} {label}"),
            Self::Speak { character, lines, .. } => format!("พูดบท · {character} · {} บรรทัด", lines.len()),
            Self::Music { bgm: true, prompt, .. } => format!("BGM · {}", short(prompt)),
            Self::Music { prompt, .. } => format!("เพลง · {}", short(prompt)),
            Self::Sfx { prompt, .. } => format!("SFX · {}", short(prompt)),
            Self::Separate { file } => format!("แยกเสียง · {}", name(file)),
        }
    }
}

fn short(text: &str) -> String {
    let mut out: String = text.chars().take(40).collect();
    if text.chars().count() > 40 {
        out.push('…');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn job_request_round_trips_with_defaults() {
        let json = r#"{"kind":"sfx","prompt":"door slam","duration_s":4}"#;
        let request: JobRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.model(), "sa3-small-sfx");
        let JobRequest::Sfx { takes, .. } = &request else { panic!() };
        assert_eq!(*takes, 1);
        let back: JobRequest = serde_json::from_str(&serde_json::to_string(&request).unwrap()).unwrap();
        assert_eq!(back, request);
    }

    #[test]
    fn tiers_follow_gpu_memory() {
        assert_eq!(Tier::of(0.0), Tier::Cpu);
        assert_eq!(Tier::of(4.0), Tier::Low);
        assert_eq!(Tier::of(8.0), Tier::Mid);
        assert_eq!(Tier::of(32.0), Tier::High);
    }

    #[test]
    fn thai_transcription_uses_openthai() {
        let request = JobRequest::Transcribe {
            file: "a.wav".into(),
            language: "th".into(),
            speakers: true,
            script: vec![],
            out_dir: String::new(),
        };
        assert_eq!(request.model(), "openthai-edge");
    }
}
