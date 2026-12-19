// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! `ingodaudio`: everything the window does, from a terminal or another app. Add `--json` to any
//! command for machine-readable output. Jobs run here, in this process, one after another.

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use ingodaudio_contracts::{Device, DramaEdition, JobRequest, SoundKind};
use ingodaudio_contracts::{BrainProvider, Effort};
use ingodaudio_engine::{Engine, agent, audiocpp, hardware, jobs, models, queue::Queue};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(name = "ingodaudio", version, about = "INGODAUDIO by INGODSTUDIO: transcribe, subtitles, character voices, songs, BGM, SFX — local, no Python")]
struct Cli {
    /// Settings file (default %APPDATA%\INGODAUDIO\settings.json or INGODAUDIO_SETTINGS).
    #[arg(long, global = true)]
    settings: Option<PathBuf>,
    /// Answer in JSON.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// The machine, the folders and which models are ready.
    Info,
    /// Check that everything a job needs is in place, without running a model (dry test).
    Doctor,
    /// Change settings.
    Set {
        #[arg(long)]
        models_root: Option<String>,
        #[arg(long)]
        library_root: Option<String>,
        #[arg(long)]
        audiocpp_dir: Option<String>,
        #[arg(long)]
        ffmpeg: Option<String>,
        /// auto, cpu or gpu
        #[arg(long)]
        device: Option<String>,
        #[arg(long)]
        threads: Option<usize>,
        /// anygpu or max
        #[arg(long)]
        drama_edition: Option<String>,
        /// Accept a model's terms: drama3 or yue2 (after reading them).
        #[arg(long)]
        accept: Vec<String>,
    },
    /// The model catalog with what is installed.
    Models,
    /// Download audio.cpp (`runtime`) or a model whose license lets the app pass it on.
    Install { id: String },
    /// Where to download a model yourself and where to put each file.
    Links { id: String },
    /// Hash a model's files against the tested ones.
    Verify { id: String },
    /// Everything in the Sound Library (the same as library-index.json).
    Library,
    /// Add a character.
    Character { name: String, #[arg(long, default_value = "")] note: String },
    /// Make a voice the master of its character.
    Master { character: String, label: String },
    /// Words and timed subtitles (SRT, VTT, TXT) plus speakers.
    Transcribe {
        file: PathBuf,
        /// th (OpenThai Edge) or auto / en / zh / ja / ko … (Qwen3-ASR)
        #[arg(long, default_value = "th")]
        language: String,
        #[arg(long)]
        no_speakers: bool,
        /// A text file with the script's lines; the subtitles follow them.
        #[arg(long)]
        script: Option<PathBuf>,
        #[arg(long, default_value = "")]
        out: String,
    },
    /// Beats, BPM, meter, hits and speakers, with markers for editors.
    Analyze { file: PathBuf },
    /// A new voice for a character, from a description.
    Design { character: String, label: String, #[arg(long)] desc: String, #[arg(long)] text: String, #[arg(long)] seed: Option<u64> },
    /// A voice copied from a recording you may use.
    Clone { character: String, label: String, file: PathBuf, #[arg(long)] text: String, #[arg(long)] owner: String },
    /// Lines said by a character with its master voice.
    Speak {
        character: String,
        /// A line (repeat for more).
        #[arg(long = "line")]
        lines: Vec<String>,
        /// A text file, one line each.
        #[arg(long)]
        lines_file: Option<PathBuf>,
        #[arg(long)]
        voice: Option<String>,
        /// auto, drama3 or voxcpm2
        #[arg(long, default_value = "auto")]
        engine: String,
    },
    /// A song (with --lyrics) or background music (--bgm).
    Music {
        prompt: String,
        #[arg(long, default_value = "")]
        lyrics: String,
        #[arg(long)]
        lyrics_file: Option<PathBuf>,
        #[arg(long, default_value_t = 30.0)]
        seconds: f32,
        #[arg(long)]
        bgm: bool,
        /// ace-step-xl-sft or yue2
        #[arg(long, default_value = "ace-step-xl-sft")]
        model: String,
        #[arg(long)]
        seed: Option<u64>,
        #[arg(long, default_value = "")]
        title: String,
    },
    /// Sound effects.
    Sfx {
        prompt: String,
        #[arg(long, default_value_t = 4.0)]
        seconds: f32,
        /// sa3-small-sfx or sa3-medium
        #[arg(long, default_value = "sa3-small-sfx")]
        model: String,
        #[arg(long, default_value_t = 1)]
        takes: u32,
        #[arg(long)]
        seed: Option<u64>,
        #[arg(long, default_value = "")]
        title: String,
    },
    /// Speech, music and effects out of a video or a mix.
    Separate { file: PathBuf },
    /// Talk to GODO, the in-app agent. It works the library and the jobs step by step and asks
    /// before any step that loads a model, unless --autopilot.
    Godo {
        /// What you want, in your own words. Leave out with --approve or --decline.
        message: Option<String>,
        /// Continue a chat (its id from an earlier answer).
        #[arg(long)]
        chat: Option<String>,
        /// Run the steps GODO is waiting on.
        #[arg(long, conflicts_with = "decline")]
        approve: bool,
        /// Refuse the steps GODO is waiting on.
        #[arg(long)]
        decline: bool,
        /// Run every step without asking.
        #[arg(long)]
        autopilot: bool,
    },
    /// GODO's brain: the connected ChatGPT account (GPT-6-Luna, high effort, by default) or a model on this PC.
    Brain {
        #[command(subcommand)]
        action: BrainAction,
    },
}

#[derive(Subcommand)]
enum BrainAction {
    /// Which brain GODO uses and whether a ChatGPT account is connected.
    Status,
    /// Connect a ChatGPT account: open the link, sign in and enter the code shown.
    Login,
    /// Forget the connected ChatGPT account.
    Logout,
    /// The models the connected ChatGPT account may use.
    Models,
    /// Use a model of the ChatGPT account, e.g. `brain use gpt-6-luna --effort high`.
    Use {
        model: String,
        #[arg(long, default_value = "high")]
        effort: String,
    },
    /// Use a model on this PC behind an OpenAI-compatible endpoint.
    Local {
        #[arg(long, default_value = ingodaudio_contracts::brain::DEFAULT_LOCAL_URL)]
        url: String,
        #[arg(long, default_value = ingodaudio_contracts::brain::DEFAULT_LOCAL_MODEL)]
        model: String,
    },
}

fn main() {
    let cli = Cli::parse();
    let json = cli.json;
    if let Err(error) = run(cli) {
        if json {
            println!("{}", json!({"ok": false, "error": format!("{error:#}")}));
        } else {
            eprintln!("error: {error:#}");
        }
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> Result<()> {
    agent::init();
    let mut engine = Engine::load(cli.settings.as_deref())?;
    let out = |value: Value, text: String| {
        if cli.json {
            println!("{}", serde_json::to_string_pretty(&value).unwrap_or_default());
        } else {
            println!("{text}");
        }
    };
    let job = |request: JobRequest, engine: &Engine| -> Result<()> {
        let hardware = hardware::detect(&engine.settings);
        let mut progress = |message: &str| {
            if !cli.json {
                eprintln!("· {message}");
            }
        };
        let cancelled = || false;
        let mut ctx = jobs::Ctx { engine, hardware: &hardware, progress: &mut progress, cancelled: &cancelled };
        let started = std::time::Instant::now();
        let files = jobs::run(&request, &mut ctx)?;
        let seconds = started.elapsed().as_secs_f64();
        out(
            json!({"ok": true, "files": files, "seconds": seconds}),
            format!("{}\n({seconds:.1} s)", files.iter().map(|f| f.display().to_string()).collect::<Vec<_>>().join("\n")),
        );
        Ok(())
    };
    match cli.command {
        Command::Info => {
            let hw = hardware::detect(&engine.settings);
            let list = models::list(&engine);
            let ready: Vec<&str> = list.iter().filter(|m| m.installed).map(|m| m.id.as_str()).collect();
            let text = format!(
                "INGODAUDIO {}\nCPU: {} ({} threads), RAM {:.0} GB\nGPU: {}\nTier: {:?}\nModels: {}\nLibrary: {}\naudio.cpp: {}\nReady: {}",
                ingodaudio_contracts::APP_VERSION,
                hw.cpu,
                hw.cores,
                hw.ram_gb,
                if hw.gpus.is_empty() { "-".into() } else { hw.gpus.iter().map(|g| format!("{} {:.0} GB", g.name, g.vram_gb)).collect::<Vec<_>>().join(", ") },
                hw.tier,
                engine.settings.models_root,
                engine.settings.library_root,
                audiocpp::locate(&engine.settings).map_or("not installed".into(), |p| p.display().to_string()),
                ready.join(", ")
            );
            out(json!({"version": ingodaudio_contracts::APP_VERSION, "hardware": hw, "settings": engine.settings, "ready": ready}), text);
        }
        Command::Doctor => {
            let report = doctor(&engine);
            let ok = report.iter().all(|(_, pass, _)| *pass);
            let text = report.iter().map(|(name, pass, note)| format!("{} {name}: {note}", if *pass { "✔" } else { "✘" })).collect::<Vec<_>>().join("\n");
            out(json!({"ok": ok, "checks": report.iter().map(|(n, p, note)| json!({"check": n, "ok": p, "note": note})).collect::<Vec<_>>()}), text);
            if !ok {
                std::process::exit(2);
            }
        }
        Command::Set { models_root, library_root, audiocpp_dir, ffmpeg, device, threads, drama_edition, accept } => {
            let s = &mut engine.settings;
            if let Some(v) = models_root { s.models_root = v; }
            if let Some(v) = library_root { s.library_root = v; }
            if let Some(v) = audiocpp_dir { s.audiocpp_dir = v; }
            if let Some(v) = ffmpeg { s.ffmpeg = v; }
            if let Some(v) = threads { s.threads = v; }
            if let Some(v) = device {
                s.device = match v.as_str() { "cpu" => Device::Cpu, "gpu" => Device::Gpu, "auto" => Device::Auto, other => bail!("device {other}?") };
            }
            if let Some(v) = drama_edition {
                s.drama_edition = match v.as_str() { "anygpu" => DramaEdition::AnyGpu, "max" => DramaEdition::Max, other => bail!("edition {other}?") };
            }
            for terms in accept {
                let when = Some(ingodaudio_library::now());
                match terms.as_str() { "drama3" => s.accepted.drama3 = when, "yue2" => s.accepted.yue2 = when, other => bail!("terms {other}?") }
            }
            engine.save()?;
            out(json!(engine.settings), format!("saved {}", engine.settings_file.display()));
        }
        Command::Models => {
            let list = models::list(&engine);
            let text = list
                .iter()
                .map(|m| {
                    let state = if m.installed { if m.mismatched.is_empty() { "✔" } else { "≠" } } else if m.manual { "↗" } else { "·" };
                    format!("{state} {:20} {} — {}", m.id, m.name, if m.manual && !m.installed { format!("download it yourself: ingodaudio links {}", m.id) } else { m.role_en.clone() })
                })
                .collect::<Vec<_>>()
                .join("\n");
            out(json!(list), text);
        }
        Command::Install { id } => {
            let mut last = 0;
            let mut progress = |got: u64, total: u64| {
                let percent = if total > 0 { got * 100 / total } else { 0 };
                if percent != last && !cli.json {
                    last = percent;
                    eprint!("\r{percent}%");
                }
            };
            if id == "runtime" {
                let dir = audiocpp::install(&engine.settings, &mut progress)?;
                out(json!({"ok": true, "runtime": dir}), format!("\naudio.cpp → {}", dir.display()));
            } else {
                models::install(&engine, &id, &mut progress)?;
                out(json!({"ok": true, "model": id}), format!("\ninstalled {id}"));
            }
        }
        Command::Links { id } => {
            let links = models::links(&engine, &id)?;
            let text = links.iter().map(|(link, path)| format!("{link}\n  → {}", path.display())).collect::<Vec<_>>().join("\n");
            out(json!(links.iter().map(|(link, path)| json!({"link": link, "path": path})).collect::<Vec<_>>()), text);
        }
        Command::Verify { id } => {
            let differ = models::verify(&engine, &id)?;
            out(json!({"ok": differ.is_empty(), "differ": differ}), if differ.is_empty() { format!("{id}: all files match") } else { format!("{id}: differ {differ:?}") });
        }
        Command::Library => {
            let index = engine.library()?.index()?;
            let text = index
                .characters
                .iter()
                .map(|c| {
                    let master = c.voices.iter().find(|v| v.master).map_or("-".into(), |v| v.label.clone());
                    format!("{} {} · master: {master} · {} voices · {} lines", c.character.id, c.character.name, c.voices.len(), c.lines.len())
                })
                .chain(SoundKind::ALL.iter().filter(|k| !matches!(k, SoundKind::Voice | SoundKind::Line)).map(|kind| {
                    format!("{}: {}", kind.folder(), index.sounds.iter().filter(|s| s.card.kind == *kind).count())
                }))
                .collect::<Vec<_>>()
                .join("\n");
            out(json!(index), text);
        }
        Command::Character { name, note } => {
            let c = engine.library()?.create_character(&name, &note)?;
            out(json!(c), format!("{} {}", c.id, c.name));
        }
        Command::Master { character, label } => {
            engine.library()?.set_master(&character, &label)?;
            out(json!({"ok": true}), format!("{label} is the master of {character}"));
        }
        Command::Transcribe { file, language, no_speakers, script, out: out_dir } => {
            let script = match script { Some(f) => read_lines(&f)?, None => Vec::new() };
            job(JobRequest::Transcribe { file: path(&file), language, speakers: !no_speakers, script, out_dir }, &engine)?;
        }
        Command::Analyze { file } => job(JobRequest::Analyze { file: path(&file) }, &engine)?,
        Command::Design { character, label, desc, text, seed } => {
            job(JobRequest::DesignVoice { character, label, description: desc, sample_text: text, seed }, &engine)?;
        }
        Command::Clone { character, label, file, text, owner } => {
            job(JobRequest::CloneVoice { character, label, file: path(&file), ref_text: text, consent_owner: owner }, &engine)?;
        }
        Command::Speak { character, mut lines, lines_file, voice, engine: which } => {
            if let Some(f) = lines_file {
                lines.extend(read_lines(&f)?);
            }
            job(JobRequest::Speak { character, voice, lines, engine: which }, &engine)?;
        }
        Command::Music { prompt, mut lyrics, lyrics_file, seconds, bgm, model, seed, title } => {
            if let Some(f) = lyrics_file {
                lyrics = std::fs::read_to_string(&f).with_context(|| format!("read {}", f.display()))?;
            }
            job(JobRequest::Music { prompt, lyrics, duration_s: seconds, model, bgm, seed, title }, &engine)?;
        }
        Command::Sfx { prompt, seconds, model, takes, seed, title } => {
            job(JobRequest::Sfx { prompt, duration_s: seconds, model, takes, seed, title }, &engine)?;
        }
        Command::Separate { file } => job(JobRequest::Separate { file: path(&file) }, &engine)?,
        Command::Godo { message, chat, approve, decline, autopilot } => {
            let settings_file = engine.settings_file.clone();
            let file = settings_file.clone();
            let queue = Queue::start(move || Engine::load(Some(&file)));
            let stop = std::sync::atomic::AtomicBool::new(false);
            let quiet = cli.json;
            let shown = std::sync::Mutex::new(0usize);
            let progress = move |session: &ingodaudio_godo::Session| {
                if quiet {
                    return;
                }
                let mut seen = shown.lock().expect("lines shown");
                for line in session.lines.iter().skip(*seen) {
                    eprintln!("{}", godo_line(line));
                }
                *seen = session.lines.len();
            };
            let desk = agent::Desk { settings_file: &settings_file, queue: &queue, stop: &stop, progress: &progress };
            let turn = if approve || decline {
                let chat = chat.context("--approve and --decline need --chat")?;
                agent::answer(&desk, &chat, approve, autopilot)?
            } else {
                let message = message.context("Write a message to GODO")?;
                agent::talk(&desk, chat.as_deref(), &message, autopilot)?
            };
            let text = match &turn.outcome {
                ingodaudio_godo::Outcome::Approval { steps } => format!(
                    "\nGODO waits for you: {}\nRun them: ingodaudio godo --chat {} --approve   (or --decline)",
                    steps.iter().map(|s| s.request().to_string()).collect::<Vec<_>>().join(" · "),
                    turn.session.id
                ),
                other => format!("\n[{}] chat {}", serde_json::to_value(other).ok().and_then(|v| v["state"].as_str().map(str::to_owned)).unwrap_or_default(), turn.session.id),
            };
            out(json!(turn), text);
        }
        Command::Brain { action } => match action {
            BrainAction::Status => {
                let account = ingodaudio_brain::account();
                out(
                    json!({"brain": engine.settings.brain, "account": account}),
                    format!(
                        "GODO's brain: {}\nChatGPT: {}",
                        engine.settings.brain.title(),
                        if account.signed_in { format!("connected ({} · {})", account.email, account.plan) } else { "not connected — ingodaudio brain login".into() }
                    ),
                );
            }
            BrainAction::Login => {
                let json_out = cli.json;
                ingodaudio_brain::chatgpt::device_login(
                    |code| {
                        if json_out {
                            println!("{}", json!({"open": code.url, "code": code.code}));
                        } else {
                            println!("Open {} , sign in to ChatGPT and enter the code: {}", code.url, code.code);
                        }
                    },
                    || false,
                )?;
                let account = ingodaudio_brain::account();
                out(json!(account), format!("Connected: {} ({})", account.email, account.plan));
            }
            BrainAction::Logout => {
                ingodaudio_brain::chatgpt::logout()?;
                out(json!({"ok": true}), "ChatGPT account forgotten".into());
            }
            BrainAction::Models => {
                let list = ingodaudio_brain::chatgpt::models()?;
                let text = list
                    .iter()
                    .map(|m| format!("{:16} {} — efforts: {}", m.id, m.title, m.efforts.iter().map(|e| e.as_str()).collect::<Vec<_>>().join(", ")))
                    .collect::<Vec<_>>()
                    .join("\n");
                out(json!(list), text);
            }
            BrainAction::Use { model, effort } => {
                engine.settings.brain.provider = BrainProvider::Chatgpt;
                engine.settings.brain.model = model.trim().to_owned();
                engine.settings.brain.effort = Effort::parse(&effort).with_context(|| format!("Unknown effort {effort}"))?;
                engine.settings.brain.validate().map_err(anyhow::Error::msg)?;
                engine.save()?;
                out(json!(engine.settings.brain), format!("GODO's brain: {}", engine.settings.brain.title()));
            }
            BrainAction::Local { url, model } => {
                engine.settings.brain.provider = BrainProvider::Local;
                engine.settings.brain.local_url = url;
                engine.settings.brain.local_model = model;
                engine.settings.brain.validate().map_err(anyhow::Error::msg)?;
                engine.save()?;
                out(json!(engine.settings.brain), format!("GODO's brain: {}", engine.settings.brain.title()));
            }
        },
    }
    Ok(())
}

fn path(file: &Path) -> String {
    std::fs::canonicalize(file).map_or_else(|_| file.display().to_string(), |p| p.display().to_string().trim_start_matches(r"\\?\").to_string())
}

fn read_lines(file: &Path) -> Result<Vec<String>> {
    Ok(std::fs::read_to_string(file)
        .with_context(|| format!("read {}", file.display()))?
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect())
}

/// Every check a job depends on, without loading a model.
fn doctor(engine: &Engine) -> Vec<(String, bool, String)> {
    let mut report = Vec::new();
    let ffmpeg = std::process::Command::new(engine.ffmpeg()).arg("-version").output();
    report.push(("FFmpeg".into(), ffmpeg.as_ref().is_ok_and(|o| o.status.success()), engine.ffmpeg().display().to_string()));
    let runtime = audiocpp::locate(&engine.settings);
    report.push(("audio.cpp".into(), runtime.is_some(), runtime.map_or("ingodaudio install runtime".into(), |p| p.display().to_string())));
    let library = engine.library();
    report.push(("Library".into(), library.is_ok(), match &library { Ok(l) => l.root().display().to_string(), Err(e) => e.to_string() }));
    for model in models::list(engine) {
        let note = if model.installed {
            if model.mismatched.is_empty() { "ok".to_string() } else { format!("size differs: {:?}", model.mismatched) }
        } else if model.manual {
            format!("download it yourself: ingodaudio links {}", model.id)
        } else {
            format!("ingodaudio install {}", model.id)
        };
        // Optional (manual) models do not fail the check.
        report.push((format!("model {}", model.id), (model.installed && model.mismatched.is_empty()) || model.manual, note));
    }
    report
}

/// One line of a GODO chat as the terminal shows it.
fn godo_line(line: &ingodaudio_godo::Line) -> String {
    match line.who {
        ingodaudio_godo::Who::Person => format!("you  › {}", line.text),
        ingodaudio_godo::Who::Godo => format!("GODO › {}", line.text),
        ingodaudio_godo::Who::Step => {
            let text: String = line.text.chars().take(240).collect();
            format!("     {} {} {text}", if line.failed { "✗" } else { "✓" }, line.op.as_deref().unwrap_or("?"))
        }
    }
}
