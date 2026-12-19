// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! The INGODAUDIO window: Tauri 2 with a Yew page. Every command is a thin call into
//! `ingodaudio-engine`; jobs go to the one shared queue.

use ingodaudio_contracts::{AccountModel, Character, DeviceCode, JobInfo, JobRequest, LibraryIndex, ModelEntry, Settings};
use ingodaudio_engine::{Engine, agent, audiocpp, models, queue::Queue};
use ingodaudio_godo::Session;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};
use tauri::{Manager, State};
use tauri_plugin_dialog::DialogExt;

struct App {
    queue: Queue,
    settings_file: PathBuf,
    /// Download progress per model id: (got, total, error).
    installs: Arc<Mutex<HashMap<String, (u64, u64, String)>>>,
    /// Asks GODO's running turn to stop after the step in hand.
    godo_stop: Arc<AtomicBool>,
    /// One GODO turn at a time.
    godo_busy: Arc<AtomicBool>,
    /// The ChatGPT sign-in in progress: its code, and how it ended.
    login: Arc<Mutex<Login>>,
}

#[derive(Default, Clone, serde::Serialize)]
struct Login {
    code: Option<DeviceCode>,
    running: bool,
    error: String,
    cancel: bool,
}

type Answer<T> = Result<T, String>;

fn engine(app: &App) -> Answer<Engine> {
    Engine::load(Some(&app.settings_file)).map_err(|e| format!("{e:#}"))
}

fn err(e: anyhow::Error) -> String {
    format!("{e:#}")
}

#[tauri::command]
fn info(app: State<App>) -> Answer<Value> {
    let engine = engine(&app)?;
    let hardware = app.queue.hardware(&engine);
    Ok(json!({
        "version": ingodaudio_contracts::APP_VERSION,
        "hardware": hardware,
        "settings": engine.settings,
        "settings_file": app.settings_file,
        "runtime": audiocpp::locate(&engine.settings),
    }))
}

#[tauri::command]
fn save_settings(app: State<App>, handle: tauri::AppHandle, settings: Settings) -> Answer<()> {
    let mut engine = engine(&app)?;
    engine.settings = settings;
    engine.save().map_err(err)?;
    allow_library(&handle, &engine);
    Ok(())
}

#[tauri::command]
fn models_list(app: State<App>) -> Answer<Vec<ModelEntry>> {
    Ok(models::list(&engine(&app)?))
}

/// Start a download in the background; `installs` reports its progress.
#[tauri::command]
fn install(app: State<App>, id: String) -> Answer<()> {
    let engine = engine(&app)?;
    let installs = app.installs.clone();
    installs.lock().map_err(|e| e.to_string())?.insert(id.clone(), (0, 0, String::new()));
    std::thread::spawn(move || {
        let progress_map = installs.clone();
        let key = id.clone();
        let mut progress = move |got: u64, total: u64| {
            if let Ok(mut map) = progress_map.lock() {
                map.insert(key.clone(), (got, total, String::new()));
            }
        };
        let result = if id == "runtime" { audiocpp::install(&engine.settings, &mut progress).map(|_| ()) } else { models::install(&engine, &id, &mut progress) };
        if let Ok(mut map) = installs.lock() {
            match result {
                Ok(()) => {
                    map.remove(&id);
                }
                Err(e) => {
                    map.insert(id, (0, 0, format!("{e:#}")));
                }
            }
        }
    });
    Ok(())
}

#[tauri::command]
fn installs(app: State<App>) -> Answer<Value> {
    let map = app.installs.lock().map_err(|e| e.to_string())?;
    Ok(json!(map.iter().map(|(id, (got, total, error))| (id.clone(), json!({"got": got, "total": total, "error": error}))).collect::<HashMap<_, _>>()))
}

#[tauri::command]
fn library(app: State<App>) -> Answer<LibraryIndex> {
    engine(&app)?.library().and_then(|l| l.index()).map_err(err)
}

#[tauri::command]
fn create_character(app: State<App>, name: String, note: String) -> Answer<Character> {
    engine(&app)?.library().and_then(|l| l.create_character(&name, &note)).map_err(err)
}

#[tauri::command]
fn set_master(app: State<App>, character: String, label: String) -> Answer<()> {
    engine(&app)?.library().and_then(|l| l.set_master(&character, &label)).map_err(err)
}

#[tauri::command]
fn trash(app: State<App>, path: String) -> Answer<()> {
    engine(&app)?.library().and_then(|l| l.trash(Path::new(&path))).map_err(err)
}

#[tauri::command]
fn submit(app: State<App>, request: JobRequest) -> Answer<u64> {
    Ok(app.queue.submit(request))
}

#[tauri::command]
fn jobs(app: State<App>) -> Answer<Vec<JobInfo>> {
    Ok(app.queue.list())
}

#[tauri::command]
fn cancel(app: State<App>, id: u64) -> Answer<()> {
    app.queue.cancel(id);
    Ok(())
}

#[tauri::command]
fn clear_jobs(app: State<App>) -> Answer<()> {
    app.queue.clear();
    Ok(())
}

/// A text file the app wrote (subtitles, analysis), for showing in the window.
#[tauri::command]
fn read_text(app: State<App>, path: String) -> Answer<String> {
    let engine = engine(&app)?;
    let path = PathBuf::from(&path);
    if !path.starts_with(&engine.settings.library_root) {
        return Err("only files inside the library can be read".into());
    }
    std::fs::read_to_string(&path).map_err(|e| e.to_string())
}

/// Show a file in Explorer, or open a folder.
#[tauri::command]
fn reveal(path: String) -> Answer<()> {
    let path = PathBuf::from(path);
    let mut command = std::process::Command::new("explorer");
    if path.is_file() {
        command.arg(format!("/select,{}", path.display()));
    } else {
        std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
        command.arg(&path);
    }
    command.spawn().map_err(|e| e.to_string())?;
    Ok(())
}

/// Open a model's page in the browser (https only).
#[tauri::command]
fn open_url(url: String) -> Answer<()> {
    if !url.starts_with("https://") {
        return Err("only https links".into());
    }
    std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", &url]).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn pick_file(handle: tauri::AppHandle, kind: String) -> Answer<Option<String>> {
    let dialog = handle.dialog().file();
    let dialog = match kind.as_str() {
        "media" => dialog.add_filter("Audio / Video", &["wav", "mp3", "m4a", "flac", "ogg", "aac", "mp4", "mov", "mkv", "webm"]),
        "text" => dialog.add_filter("Text", &["txt", "md"]),
        _ => dialog,
    };
    let picked = tauri::async_runtime::spawn_blocking(move || dialog.blocking_pick_file()).await.map_err(|e| e.to_string())?;
    Ok(picked.and_then(|p| p.into_path().ok()).map(|p| p.display().to_string()))
}

#[tauri::command]
async fn pick_folder(handle: tauri::AppHandle) -> Answer<Option<String>> {
    let dialog = handle.dialog().file();
    let picked = tauri::async_runtime::spawn_blocking(move || dialog.blocking_pick_folder()).await.map_err(|e| e.to_string())?;
    Ok(picked.and_then(|p| p.into_path().ok()).map(|p| p.display().to_string()))
}

// ---- GODO ----

/// The chat to show: the one asked for, else the latest, else a new one (saved on its first message).
#[tauri::command]
fn godo_open(app: State<App>, id: Option<String>) -> Answer<Session> {
    if let Some(id) = id {
        return agent::load(&app.settings_file, &id).or_else(|_| Ok(Session::new(id)));
    }
    match agent::chats(&app.settings_file).first() {
        Some(chat) => agent::load(&app.settings_file, &chat.id).map_err(err),
        None => Ok(Session::new(agent::new_id())),
    }
}

#[tauri::command]
fn godo_new() -> Session {
    Session::new(agent::new_id())
}

#[tauri::command]
fn godo_chats(app: State<App>) -> Vec<agent::Chat> {
    agent::chats(&app.settings_file)
}

#[tauri::command]
fn godo_delete(app: State<App>, id: String) -> Answer<()> {
    agent::delete(&app.settings_file, &id).map_err(err)
}

#[tauri::command]
fn godo_stop(app: State<App>) {
    app.godo_stop.store(true, Ordering::SeqCst);
}

/// One GODO turn, off the window's thread. The chat file is saved after every step, so the window
/// follows the turn by reading it again (`godo_open`).
async fn godo_turn(app: &App, work: impl FnOnce(&agent::Desk) -> anyhow::Result<agent::Turn> + Send + 'static) -> Answer<agent::Turn> {
    if app.godo_busy.swap(true, Ordering::SeqCst) {
        return Err("GODO is still working on the last message".into());
    }
    let (settings_file, queue, stop, busy) = (app.settings_file.clone(), app.queue.clone(), app.godo_stop.clone(), app.godo_busy.clone());
    let result = tauri::async_runtime::spawn_blocking(move || {
        let progress = |_: &Session| {};
        let desk = agent::Desk { settings_file: &settings_file, queue: &queue, stop: &stop, progress: &progress };
        let result = work(&desk);
        busy.store(false, Ordering::SeqCst);
        result
    })
    .await;
    match result {
        Ok(turn) => turn.map_err(err),
        Err(e) => {
            app.godo_busy.store(false, Ordering::SeqCst);
            Err(e.to_string())
        }
    }
}

#[tauri::command]
async fn godo_say(app: State<'_, App>, id: String, message: String, autopilot: bool) -> Answer<agent::Turn> {
    godo_turn(&app, move |desk| agent::talk(desk, Some(&id), &message, autopilot)).await
}

#[tauri::command]
async fn godo_answer(app: State<'_, App>, id: String, approve: bool, autopilot: bool) -> Answer<agent::Turn> {
    godo_turn(&app, move |desk| agent::answer(desk, &id, approve, autopilot)).await
}

// ---- GODO's brain ----

#[tauri::command]
fn brain_status() -> Value {
    json!(ingodaudio_brain::account())
}

/// Start the ChatGPT device sign-in; `brain_login_state` shows the link and the code.
#[tauri::command]
fn brain_login(app: State<App>) -> Answer<()> {
    {
        let mut login = app.login.lock().map_err(|e| e.to_string())?;
        if login.running {
            return Ok(());
        }
        *login = Login { running: true, ..Default::default() };
    }
    let login = app.login.clone();
    std::thread::spawn(move || {
        let shown = login.clone();
        let asked = login.clone();
        let result = ingodaudio_brain::chatgpt::device_login(
            |code| {
                if let Ok(mut state) = shown.lock() {
                    state.code = Some(code.clone());
                }
                let _ = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", &code.url]).spawn();
            },
            || asked.lock().map(|s| s.cancel).unwrap_or(true),
        );
        if let Ok(mut state) = login.lock() {
            state.running = false;
            state.code = None;
            state.error = result.err().map(|e| format!("{e:#}")).unwrap_or_default();
        }
    });
    Ok(())
}

#[tauri::command]
fn brain_login_state(app: State<App>) -> Answer<Login> {
    app.login.lock().map(|l| l.clone()).map_err(|e| e.to_string())
}

#[tauri::command]
fn brain_login_cancel(app: State<App>) {
    if let Ok(mut login) = app.login.lock() {
        login.cancel = true;
    }
}

#[tauri::command]
fn brain_logout() -> Answer<()> {
    ingodaudio_brain::chatgpt::logout().map_err(err)
}

#[tauri::command]
async fn brain_models() -> Answer<Vec<AccountModel>> {
    tauri::async_runtime::spawn_blocking(ingodaudio_brain::chatgpt::models).await.map_err(|e| e.to_string())?.map_err(err)
}

fn allow_library(handle: &tauri::AppHandle, engine: &Engine) {
    let root = PathBuf::from(&engine.settings.library_root);
    if std::fs::create_dir_all(&root).is_ok() {
        let _ = handle.asset_protocol_scope().allow_directory(&root, true);
    }
}

fn main() {
    agent::init();
    let settings_file = ingodaudio_engine::settings::default_file();
    let file = settings_file.clone();
    let queue = Queue::start(move || Engine::load(Some(&file)));
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(App {
            queue,
            settings_file: settings_file.clone(),
            installs: Arc::default(),
            godo_stop: Arc::default(),
            godo_busy: Arc::default(),
            login: Arc::default(),
        })
        .setup(move |app| {
            if let Ok(engine) = Engine::load(Some(&settings_file)) {
                if !settings_file.is_file() {
                    let _ = engine.save();
                }
                allow_library(app.handle(), &engine);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            info, save_settings, models_list, install, installs, library, create_character, set_master, trash, submit, jobs, cancel, clear_jobs,
            read_text, reveal, open_url, pick_file, pick_folder, godo_open, godo_new, godo_chats, godo_delete, godo_stop, godo_say,
            godo_answer, brain_status, brain_login, brain_login_state, brain_login_cancel, brain_logout, brain_models
        ])
        .run(tauri::generate_context!())
        .expect("run INGODAUDIO");
}
