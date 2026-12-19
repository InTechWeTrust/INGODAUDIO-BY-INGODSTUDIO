// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! GODO in INGODAUDIO, shared by the window and the `ingodaudio godo` command: its brain is the
//! person's choice in Settings (GPT-6-Luna, high effort, by default), its hands are the app's own
//! library calls and the shared job queue, and its chats are JSON files in `<settings folder>\godo`.

use crate::{Engine, audiocpp, models, queue::Queue, settings};
use anyhow::{Context, Result, bail, ensure};
use ingodaudio_contracts::{JobRequest, JobState, SoundKind};
use ingodaudio_godo::{Brain, Hands, Outcome, Session, Step, tools};
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const WAIT_DEFAULT: u64 = 600;
const WAIT_MAX: u64 = 900;
/// Text files GODO may read: what the app writes.
const TEXT_KINDS: [&str; 5] = ["srt", "vtt", "txt", "json", "edl"];
const TEXT_MAX: u64 = 512 * 1024;

/// Where the app keeps its own ChatGPT sign-in: beside the app's real settings, even while a test
/// settings file is in use, so one sign-in serves the window and the command.
pub fn init() {
    ingodaudio_brain::set_home(settings::app_dir().join("codex"));
}

fn godo_dir(settings_file: &Path) -> PathBuf {
    settings_file.parent().map(|p| p.join("godo")).unwrap_or_else(|| PathBuf::from("godo"))
}

/// The brain the person chose in Settings.
pub struct AppBrain<'a> {
    pub settings_file: &'a Path,
}

impl Brain for AppBrain<'_> {
    fn think(&self, instructions: &str, request: &str) -> Result<String> {
        let engine = Engine::load(Some(self.settings_file))?;
        ingodaudio_brain::chat(&engine.settings.brain, instructions, request)
    }
}

/// GODO's hands: the library and the queue.
pub struct Desk<'a> {
    pub settings_file: &'a Path,
    pub queue: &'a Queue,
    pub stop: &'a AtomicBool,
    pub progress: &'a (dyn Fn(&Session) + Sync),
}

impl Desk<'_> {
    fn engine(&self) -> Result<Engine> {
        Engine::load(Some(self.settings_file))
    }
}

impl Hands for Desk<'_> {
    fn act(&self, step: &Step) -> Result<Value> {
        let args = step.args_value();
        let engine = self.engine()?;
        let text = |name: &str| args[name].as_str().map(str::trim).filter(|s| !s.is_empty()).with_context(|| format!("{} needs {name}", step.op));
        match step.op.as_str() {
            "info" => Ok(info(&engine, self.queue)),
            "models" => Ok(json!(models::list(&engine).iter().map(|m| json!({
                "id": m.id, "name": m.name, "does": m.role_en, "license": m.license,
                "ready": m.installed, "manual": m.manual, "needs_accept": m.terms,
            })).collect::<Vec<_>>())),
            "links" => Ok(json!(models::links(&engine, text("id")?)?.iter().map(|(link, path)| json!({"link": link, "put_here": path})).collect::<Vec<_>>())),
            "library" => library(&engine),
            "jobs" => Ok(json!(self.queue.list())),
            "wait_job" => wait_job(self.queue, self.stop, &args),
            "read_text" => read_text(&engine, text("path")?),
            "character_add" => Ok(json!(engine.library()?.create_character(text("name")?, args["note"].as_str().unwrap_or(""))?)),
            "set_master" => {
                engine.library()?.set_master(text("character")?, text("label")?)?;
                Ok(json!({"ok": true}))
            }
            "cancel_job" => {
                let id = args["job"].as_u64().context("cancel_job needs job")?;
                ensure!(self.queue.get(id).is_some(), "No job {id}");
                self.queue.cancel(id);
                Ok(json!({"cancelled": id}))
            }
            op if tools::JOBS.contains(&op) => {
                let mut fields = args.as_object().cloned().unwrap_or_default();
                fields.insert("kind".into(), json!(op));
                let request: JobRequest = serde_json::from_value(Value::Object(fields)).with_context(|| format!("The fields of {op} do not fit; see its tool line"))?;
                ready(&engine, &request)?;
                let id = self.queue.submit(request.clone());
                Ok(json!({"job": id, "title": request.title(), "model": request.model()}))
            }
            op => bail!("Unknown operation {op}"),
        }
    }

    fn situation(&self) -> String {
        situation(self).unwrap_or_else(|e| format!("(workspace unreadable: {e:#})"))
    }

    fn guidance(&self) -> String {
        self.engine().map(|e| e.settings.godo_instructions).unwrap_or_default()
    }

    fn progress(&self, session: &Session) {
        let _ = save(self.settings_file, session);
        (self.progress)(session);
    }

    fn stop_requested(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }
}

fn info(engine: &Engine, queue: &Queue) -> Value {
    let hardware = queue.hardware(engine);
    let ready: Vec<String> = models::list(engine).into_iter().filter(|m| m.installed).map(|m| m.id).collect();
    json!({
        "version": ingodaudio_contracts::APP_VERSION,
        "hardware": hardware,
        "models_folder": engine.settings.models_root,
        "library_folder": engine.settings.library_root,
        "audio_cpp": audiocpp::locate(&engine.settings).is_some(),
        "ready_models": ready,
        "accepted": engine.settings.accepted,
    })
}

/// A job whose model is missing fails at once with the reason and the links, not in the queue.
fn ready(engine: &Engine, request: &JobRequest) -> Result<()> {
    let id = match request.model().as_str() {
        "drama3-thai" => match engine.settings.drama_edition {
            ingodaudio_contracts::DramaEdition::Max => "drama3-thai-max".to_owned(),
            _ => "drama3-thai-anygpu".to_owned(),
        },
        other => other.to_owned(),
    };
    let Some(model) = models::list(engine).into_iter().find(|m| m.id == id) else { return Ok(()) };
    if model.installed {
        return Ok(());
    }
    if model.manual {
        bail!("{} is not in the Models folder yet. The person downloads it themselves (links: {}).", model.name, model.id);
    }
    bail!("{} is not installed. The person installs it in Settings & Models.", model.name)
}

/// The library as GODO reads it: who speaks with which voice, and every file with its path.
fn library(engine: &Engine) -> Result<Value> {
    let index = engine.library()?.index()?;
    let characters: Vec<Value> = index
        .characters
        .iter()
        .map(|c| json!({
            "id": c.character.id, "name": c.character.name, "note": c.character.note,
            "voices": c.voices.iter().map(|v| json!({"label": v.label, "master": v.master, "file": v.file, "said": v.ref_text})).collect::<Vec<_>>(),
            "lines": c.lines.iter().rev().take(20).map(|l| json!({"title": l.card.title, "path": l.path})).collect::<Vec<_>>(),
        }))
        .collect();
    let sounds: Vec<Value> = index
        .sounds
        .iter()
        .filter(|s| !matches!(s.card.kind, SoundKind::Voice | SoundKind::Line))
        .rev()
        .take(60)
        .map(|s| json!({"kind": s.card.kind.folder(), "title": s.card.title, "path": s.path}))
        .collect();
    Ok(json!({"root": index.root, "characters": characters, "sounds": sounds}))
}

fn read_text(engine: &Engine, path: &str) -> Result<Value> {
    let path = PathBuf::from(path);
    let kind = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    ensure!(TEXT_KINDS.contains(&kind.as_str()), "read_text reads only SRT, VTT, TXT, JSON and EDL files");
    let meta = fs::metadata(&path).with_context(|| format!("No file {}", path.display()))?;
    ensure!(meta.is_file() && meta.len() <= TEXT_MAX, "The file is too large to read");
    // Settings files are not GODO's to read.
    let settings_dir = engine.settings_file.parent().map(Path::to_owned);
    ensure!(
        settings_dir.is_none_or(|dir| !path.starts_with(&dir)),
        "The app's own settings are not readable"
    );
    Ok(Value::String(fs::read_to_string(&path).context("Not a text file")?))
}

fn wait_job(queue: &Queue, stop: &AtomicBool, args: &Value) -> Result<Value> {
    let id = args["job"].as_u64().context("wait_job needs job")?;
    let limit = Duration::from_secs(args["max_seconds"].as_u64().unwrap_or(WAIT_DEFAULT).clamp(1, WAIT_MAX));
    let started = Instant::now();
    loop {
        let job = queue.get(id).with_context(|| format!("No job {id}"))?;
        let finished = matches!(job.state, JobState::Done | JobState::Failed | JobState::Cancelled);
        if finished || started.elapsed() >= limit || stop.load(Ordering::SeqCst) {
            return Ok(json!({
                "job": job.id, "title": job.title, "state": job.state, "message": job.message,
                "outputs": job.outputs, "seconds": job.seconds,
                "still_running": !finished,
            }));
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

fn situation(desk: &Desk) -> Result<String> {
    let engine = desk.engine()?;
    let mut out = String::new();
    match engine.library().and_then(|l| l.index()) {
        Ok(index) => {
            out.push_str(&format!("Library: {}\nCharacters:", index.root));
            if index.characters.is_empty() {
                out.push_str(" none");
            }
            for c in &index.characters {
                let master = c.voices.iter().find(|v| v.master).map_or("-".to_owned(), |v| v.label.clone());
                out.push_str(&format!("\n- {} {} (Master voice: {master}; voices: {})", c.character.id, c.character.name, c.voices.iter().map(|v| v.label.as_str()).collect::<Vec<_>>().join(", ")));
            }
        }
        Err(e) => out.push_str(&format!("Library unreadable: {e:#}")),
    }
    let ready: Vec<String> = models::list(&engine).into_iter().filter(|m| m.installed).map(|m| m.id).collect();
    out.push_str(&format!("\nReady models: {}", ready.join(", ")));
    let jobs = desk.queue.list();
    if !jobs.is_empty() {
        out.push_str("\nJobs (newest first):");
        for job in jobs.iter().take(8) {
            out.push_str(&format!("\n- job {} {:?} {}{}", job.id, job.state, job.title, if job.message.is_empty() { String::new() } else { format!(" — {}", job.message.chars().take(160).collect::<String>()) }));
        }
    }
    Ok(out)
}

// ---- chats ----

#[derive(Clone, Debug, Serialize)]
pub struct Chat {
    pub id: String,
    pub title: String,
    pub lines: usize,
}

fn session_file(settings_file: &Path, id: &str) -> Result<PathBuf> {
    ensure!(!id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'), "Bad chat id");
    Ok(godo_dir(settings_file).join(format!("{id}.json")))
}

pub fn save(settings_file: &Path, session: &Session) -> Result<()> {
    let file = session_file(settings_file, &session.id)?;
    fs::create_dir_all(file.parent().context("chat folder")?)?;
    let temporary = file.with_extension("json.tmp");
    fs::write(&temporary, serde_json::to_vec_pretty(session)?)?;
    fs::rename(&temporary, &file)?;
    Ok(())
}

pub fn load(settings_file: &Path, id: &str) -> Result<Session> {
    let file = session_file(settings_file, id)?;
    serde_json::from_str(&fs::read_to_string(&file).with_context(|| format!("No chat {id}"))?).context("Unreadable chat")
}

/// Chats, newest first.
pub fn chats(settings_file: &Path) -> Vec<Chat> {
    let mut out: Vec<(SystemTime, Chat)> = fs::read_dir(godo_dir(settings_file))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| {
            let session: Session = serde_json::from_str(&fs::read_to_string(e.path()).ok()?).ok()?;
            let time = e.metadata().ok()?.modified().ok()?;
            Some((time, Chat { id: session.id, title: session.title, lines: session.lines.len() }))
        })
        .collect();
    out.sort_by(|a, b| b.0.cmp(&a.0));
    out.into_iter().map(|(_, chat)| chat).collect()
}

/// Delete one chat file.
pub fn delete(settings_file: &Path, id: &str) -> Result<()> {
    let file = session_file(settings_file, id)?;
    if file.is_file() {
        fs::remove_file(file)?;
    }
    Ok(())
}

pub fn new_id() -> String {
    let ms = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    format!("g{ms}")
}

/// What one call to GODO left: how the turn ended and the whole chat.
#[derive(Clone, Debug, Serialize)]
pub struct Turn {
    pub outcome: Outcome,
    pub session: Session,
}

/// The person writes to GODO (a new chat when `id` is none).
pub fn talk(desk: &Desk, id: Option<&str>, message: &str, autopilot: bool) -> Result<Turn> {
    ensure!(!message.trim().is_empty(), "Write something to GODO");
    let mut session = match id {
        // A chat the window opened but has not saved yet starts here.
        Some(id) if !session_file(desk.settings_file, id)?.is_file() => Session::new(id),
        Some(id) => load(desk.settings_file, id)?,
        None => Session::new(new_id()),
    };
    desk.stop.store(false, Ordering::SeqCst);
    let brain = AppBrain { settings_file: desk.settings_file };
    let outcome = ingodaudio_godo::talk(&brain, desk, &mut session, message, autopilot);
    save(desk.settings_file, &session)?;
    Ok(Turn { outcome, session })
}

/// The person answers GODO's approval card.
pub fn answer(desk: &Desk, id: &str, approve: bool, autopilot: bool) -> Result<Turn> {
    let mut session = load(desk.settings_file, id)?;
    desk.stop.store(false, Ordering::SeqCst);
    let brain = AppBrain { settings_file: desk.settings_file };
    let outcome = ingodaudio_godo::answer(&brain, desk, &mut session, approve, autopilot);
    save(desk.settings_file, &session)?;
    Ok(Turn { outcome, session })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn job_steps_become_job_requests() {
        let step: Step = serde_json::from_value(json!({"op": "sfx", "prompt": "door slam", "duration_s": 3})).unwrap();
        let mut fields = step.args.clone();
        fields.insert("kind".into(), json!(step.op));
        let request: JobRequest = serde_json::from_value(Value::Object(fields)).unwrap();
        assert_eq!(request.model(), "sa3-small-sfx");
        for op in tools::JOBS {
            assert!(serde_json::from_value::<JobRequest>(json!({"kind": op})).is_err_and(|e| !e.to_string().contains("unknown variant")), "{op} is a job kind");
        }
    }

    #[test]
    fn chats_round_trip_and_bad_ids_are_refused() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let settings = dir.path().join("settings.json");
        let mut session = Session::new("g1");
        session.title = "test".into();
        save(&settings, &session)?;
        assert_eq!(load(&settings, "g1")?.title, "test");
        assert_eq!(chats(&settings).len(), 1);
        assert!(load(&settings, "../x").is_err());
        Ok(())
    }
}
