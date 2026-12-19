// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! What GODO may ask INGODAUDIO to do. Job steps carry the same fields as the app's job requests
//! (and `ingodaudio` commands), so a step GODO writes is the job a person would start. GODO
//! cannot change settings, download models or delete files.

/// How much a step costs the person if it goes wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    /// Reads only.
    Look,
    /// Writes library data the person can change back.
    Edit,
    /// Loads a model and works on the GPU or the CPU for a while, and writes sound files.
    Spend,
    /// Stops work.
    Undo,
}

impl Gate {
    /// Steps the person approves first unless GODO's autopilot is on.
    pub fn needs_approval(self) -> bool {
        matches!(self, Gate::Spend | Gate::Undo)
    }

    fn tag(self) -> &'static str {
        match self {
            Gate::Look => "read",
            Gate::Edit => "edit",
            Gate::Spend => "asks first: model work",
            Gate::Undo => "asks first: stops work",
        }
    }
}

pub struct Tool {
    pub op: &'static str,
    pub args: &'static str,
    pub about: &'static str,
    pub gate: Gate,
}

const fn tool(op: &'static str, args: &'static str, about: &'static str, gate: Gate) -> Tool {
    Tool { op, args, about, gate }
}

/// The job steps: each becomes one job of the app's queue and returns its job id.
pub const JOBS: [&str; 8] = ["transcribe", "analyze", "design_voice", "clone_voice", "speak", "music", "sfx", "separate"];

pub const TOOLS: &[Tool] = &[
    // Looking around
    tool("info", "", "The machine (CPU, GPU, tier), the Models and Library folders and which models are ready.", Gate::Look),
    tool("models", "", "Every model: what it does, its license, whether it is ready, and whether the person must download it (manual).", Gate::Look),
    tool("links", "id", "Where to download a manual model and where each file goes, to tell the person.", Gate::Look),
    tool("library", "", "The Sound Library: characters with their voices (which one is the Master) and lines, and every song, BGM, effect and stem with its file path.", Gate::Look),
    tool("jobs", "", "The job queue: each job's id, state, message and output files.", Gate::Look),
    tool("wait_job", "job, max_seconds?", "Wait until a job finishes (up to 900 s per call) and report its state, message and output files.", Gate::Look),
    tool("read_text", "path", "Read a text file the app wrote (SRT, VTT, TXT subtitles, a .json card or analysis) inside the Library or next to a transcribed file.", Gate::Look),
    // Library data
    tool("character_add", "name, note?", "Add a character to the library. Returns it with its id (c001 …).", Gate::Edit),
    tool("set_master", "character, label", "Make one voice (its label, e.g. v1) the Master voice of a character (id or name).", Gate::Edit),
    // Model work (queued; one job at a time)
    tool("transcribe", "file, language (th | auto), speakers?, script?, out_dir?", "Words and timed subtitles (SRT, VTT, TXT) of a sound or video file, with speaker names matched to library characters. th = Thai (OpenThai, CPU), auto = any language (Qwen3-ASR). script: known lines (array of strings) the subtitles follow.", Gate::Spend),
    tool("analyze", "file", "Beats, downbeats, BPM, meter, hits and speech of a sound file, with markers for editors.", Gate::Spend),
    tool("design_voice", "character, label, description, sample_text, seed?", "A new voice for a character from a description (VoxCPM2). label names it (v1, v2 …). The first voice of a character becomes its Master.", Gate::Spend),
    tool("clone_voice", "character, label, file, ref_text, consent_owner", "Copy a voice from a recording the person may use (VoxCPM2). ref_text = the words said in the recording; consent_owner = who agreed (\"self\" for the person's own voice). Never clone a voice without the owner's consent.", Gate::Spend),
    tool("speak", "character, lines, voice?, engine? (auto | voxcpm2 | drama3)", "Lines (array of strings, one file each) said by a character with its Master voice (or the voice label given). Every line is heard back and checked.", Gate::Spend),
    tool("music", "prompt, duration_s, lyrics?, bgm?, model? (ace-step-xl-sft | yue2), seed?, title?", "A song with lyrics, or background music with bgm: true (no singing). prompt = style, instruments, mood (English works best). Lyrics use [verse] / [chorus] lines.", Gate::Spend),
    tool("sfx", "prompt, duration_s, model? (sa3-small-sfx | sa3-medium), takes?, seed?, title?", "Sound effects from a description (English works best); takes 1–8 gives several to choose from.", Gate::Spend),
    tool("separate", "file", "Split a video or a mix into speech, music and effects stems (Bandit v2).", Gate::Spend),
    // Stopping work
    tool("cancel_job", "job", "Cancel a queued or running job.", Gate::Undo),
];

pub fn find(op: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|t| t.op == op)
}

/// The gate of one step.
pub fn gate_of(op: &str, _args: &serde_json::Map<String, serde_json::Value>) -> Option<Gate> {
    Some(find(op)?.gate)
}

/// The catalogue as GODO reads it in its instructions.
pub fn manual() -> String {
    TOOLS
        .iter()
        .map(|t| format!("- {}({}) [{}]: {}", t.op, t.args, t.gate.tag(), t.about))
        .collect::<Vec<_>>()
        .join("\n")
}
