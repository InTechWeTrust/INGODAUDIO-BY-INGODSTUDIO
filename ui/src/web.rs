// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! The INGODAUDIO window. Six places on the left (Transcribe & Subtitles, Character Voices, Songs &
//! BGM, Sound Effects, Library, Settings), the one job queue on the right and GODO, the in-app agent,
//! behind the round button. Thai or English.

use gloo_timers::callback::Interval;
use ingodaudio_contracts::*;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement};
use yew::prelude::*;

mod godo;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = invoke, catch)]
    async fn tauri_invoke(command: &str, args: JsValue) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = convertFileSrc)]
    fn asset_url(path: &str) -> String;
}

async fn invoke<T: DeserializeOwned>(name: &str, args: Value) -> Result<T, String> {
    let js = js_sys::JSON::parse(&args.to_string()).map_err(js_error)?;
    let answer = tauri_invoke(name, js).await.map_err(js_error)?;
    serde_wasm_bindgen::from_value(answer).map_err(|e| e.to_string())
}

fn js_error(error: JsValue) -> String {
    error.as_string().unwrap_or_else(|| format!("{error:?}"))
}

#[derive(Clone, Copy, PartialEq)]
pub enum Lang {
    Th,
    En,
}

impl Lang {
    fn t(self, th: &'static str, en: &'static str) -> &'static str {
        if self == Lang::Th { th } else { en }
    }
}

#[derive(Clone, PartialEq)]
struct Shared {
    lang: Lang,
    /// Bumped when the library changed (a job finished), so pages reload it.
    revision: u32,
    error: Callback<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Transcribe,
    Voices,
    Music,
    Sfx,
    Library,
    Settings,
}

fn input_value(e: &Event) -> String {
    e.target_unchecked_into::<HtmlInputElement>().value()
}
fn area_value(e: &InputEvent) -> String {
    e.target_unchecked_into::<HtmlTextAreaElement>().value()
}
fn text_value(e: &InputEvent) -> String {
    e.target_unchecked_into::<HtmlInputElement>().value()
}
fn select_value(e: &Event) -> String {
    e.target_unchecked_into::<HtmlSelectElement>().value()
}
fn checked(e: &Event) -> bool {
    e.target_unchecked_into::<HtmlInputElement>().checked()
}

fn file_name(path: &str) -> String {
    path.rsplit(['/', '\\']).next().unwrap_or(path).to_string()
}

/// Send a job to the queue; errors go to the banner.
fn submit(shared: &Shared, request: JobRequest) {
    let error = shared.error.clone();
    spawn_local(async move {
        if let Err(e) = invoke::<u64>("submit", json!({ "request": request })).await {
            error.emit(e);
        }
    });
}

fn pick(kind: &'static str, set: UseStateHandle<String>, error: Callback<String>) -> Callback<MouseEvent> {
    Callback::from(move |_| {
        let (set, error) = (set.clone(), error.clone());
        spawn_local(async move {
            match invoke::<Option<String>>("pick_file", json!({ "kind": kind })).await {
                Ok(Some(path)) => set.set(path),
                Ok(None) => {}
                Err(e) => error.emit(e),
            }
        });
    })
}

fn reveal(path: String) -> Callback<MouseEvent> {
    Callback::from(move |_| {
        let path = path.clone();
        spawn_local(async move {
            let _ = invoke::<()>("reveal", json!({ "path": path })).await;
        });
    })
}


/// Line icons drawn for INGODAUDIO (24×24, stroke only), in the INGODVDO style.
fn ic(name: &str) -> Html {
    let body = match name {
        "captions" => html! {<><rect x="3" y="5" width="18" height="14" rx="3"/><path d="M7 10.5h4M13.5 10.5H17M7 14.5h6.5M16 14.5h1"/></>},
        "mic" => html! {<><rect x="9" y="3.5" width="6" height="10.5" rx="3"/><path d="M5.5 11.5a6.5 6.5 0 0 0 13 0M12 18v2.5M9 20.5h6"/></>},
        "note" => html! {<><path d="M9 17.5V5.8l10-2.3v11.7"/><circle cx="6.6" cy="17.6" r="2.4"/><circle cx="16.6" cy="15.3" r="2.4"/></>},
        "spark" => html! {<path d="M12 3.5v4M12 16.5v4M3.5 12h4M16.5 12h4M6 6l2.8 2.8M15.2 15.2 18 18M6 18l2.8-2.8M15.2 8.8 18 6"/>},
        "library" => html! {<><rect x="3.5" y="4.5" width="7" height="7" rx="1.6"/><rect x="13.5" y="4.5" width="7" height="7" rx="1.6"/>
            <rect x="3.5" y="14" width="7" height="5.5" rx="1.6"/><rect x="13.5" y="14" width="7" height="5.5" rx="1.6"/></>},
        "settings" => html! {<><path d="M4 6.5h9.5M18.5 6.5H20M4 12h2.5M11.5 12H20M4 17.5h11M19.5 17.5h.5"/>
            <circle cx="16" cy="6.5" r="2.2"/><circle cx="9" cy="12" r="2.2"/><circle cx="17.2" cy="17.5" r="2.2"/></>},
        "queue" => html! {<><path d="M9 6.5h11M9 12h11M9 17.5h7"/><circle cx="5" cy="6.5" r="1.1"/><circle cx="5" cy="12" r="1.1"/><circle cx="5" cy="17.5" r="1.1"/></>},
        "file" => html! {<><path d="M14 3.5H7a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8.5z"/><path d="M14 3.5v5h5M12 17.5v-6M9.5 14 12 11.5l2.5 2.5"/></>},
        "folder" => html! {<path d="M3.5 7.5a2 2 0 0 1 2-2h3.8l2 2.2h7.2a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z"/>},
        "trash" => html! {<path d="M4.5 7h15M9.5 7V4.5h5V7M6.5 7l1 12.5h9l1-12.5M10 11v5M14 11v5"/>},
        "star" => html! {<path class="fill" d="M12 3.8l2.5 5.2 5.7.8-4.1 4 1 5.6-5.1-2.7-5.1 2.7 1-5.6-4.1-4 5.7-.8z"/>},
        "close" => html! {<path d="M6.5 6.5l11 11M17.5 6.5l-11 11"/>},
        "external" => html! {<path d="M14 4.5h5.5V10M19.5 4.5 11 13M17 14v4.5a1 1 0 0 1-1 1H5.5a1 1 0 0 1-1-1V8a1 1 0 0 1 1-1H10"/>},
        "check" => html! {<path d="M5 12.5l4.5 4.5L19 7.5"/>},
        "refresh" => html! {<path d="M19.5 12a7.5 7.5 0 1 1-2.2-5.3M19.5 4v4.2h-4.2"/>},
        "plus" => html! {<path d="M12 5v14M5 12h14"/>},
        "pulse" => html! {<path d="M3 12h4l2.5-6 5 12 2.5-6h4"/>},
        "split" => html! {<path d="M3.5 12h5l3.5-6h8.5M8.5 12l3.5 6h8.5M18 3.5 20.5 6 18 8.5M18 15.5l2.5 2.5-2.5 2.5"/>},
        "wand" => html! {<path d="M4.5 19.5 15 9M13 5V3M17 7h2M16.5 4.5 18 3M18.5 11h1M11.5 7.5l5 5"/>},
        "copy" => html! {<><rect x="8.5" y="8.5" width="11" height="11" rx="2"/><path d="M15.5 8.5V6a1.5 1.5 0 0 0-1.5-1.5H6A1.5 1.5 0 0 0 4.5 6v8A1.5 1.5 0 0 0 6 15.5h2.5"/></>},
        "play" => html! {<path d="M8 5.5v13l10.5-6.5z"/>},
        "download" => html! {<path d="M12 4v11M7.5 10.5 12 15l4.5-4.5M5 19.5h14"/>},
        "sun" => html! {<><circle cx="12" cy="12" r="3.8"/><path d="M12 3v2.2M12 18.8V21M3 12h2.2M18.8 12H21M5.6 5.6l1.6 1.6M16.8 16.8l1.6 1.6M5.6 18.4l1.6-1.6M16.8 7.2l1.6-1.6"/></>},
        "moon" => html! {<path d="M19.8 14.6A8.2 8.2 0 0 1 9.4 4.2a8.2 8.2 0 1 0 10.4 10.4z"/>},
        _ => Html::default(),
    };
    html! {<svg class="ic" viewBox="0 0 24 24" aria-hidden="true">{body}</svg>}
}

/// An icon and a label, for buttons.
fn with(icon: &str, text: impl Into<String>) -> Html {
    html! {<>{ic(icon)}<span>{text.into()}</span></>}
}

#[hook]
fn use_library(shared: &Shared) -> UseStateHandle<Option<LibraryIndex>> {
    let index = use_state(|| None::<LibraryIndex>);
    {
        let index = index.clone();
        let error = shared.error.clone();
        use_effect_with(shared.revision, move |_| {
            spawn_local(async move {
                match invoke::<LibraryIndex>("library", json!({})).await {
                    Ok(found) => index.set(Some(found)),
                    Err(e) => error.emit(e),
                }
            });
        });
    }
    index
}

#[function_component(App)]
pub fn app() -> Html {
    let lang = use_state(|| {
        let saved = web_sys::window().and_then(|w| w.local_storage().ok().flatten()).and_then(|s| s.get_item("lang").ok().flatten());
        if saved.as_deref() == Some("en") { Lang::En } else { Lang::Th }
    });
    let dark = use_state(|| {
        let saved = web_sys::window().and_then(|w| w.local_storage().ok().flatten()).and_then(|s| s.get_item("theme").ok().flatten());
        saved.as_deref() == Some("dark")
    });
    let page = use_state(|| Page::Transcribe);
    let error = use_state(String::new);
    let revision = use_state(|| 0_u32);
    let jobs = use_state(Vec::<JobInfo>::new);
    let on_error = {
        let error = error.clone();
        Callback::from(move |message: String| error.set(message))
    };
    // The queue, every second; a job that just finished reloads the library.
    {
        let jobs = jobs.clone();
        let revision = revision.clone();
        use_effect_with((), move |_| {
            let done = std::rc::Rc::new(std::cell::Cell::new(0_usize));
            let tick = move || {
                let (jobs, revision, done) = (jobs.clone(), revision.clone(), done.clone());
                spawn_local(async move {
                    if let Ok(list) = invoke::<Vec<JobInfo>>("jobs", json!({})).await {
                        let finished = list.iter().filter(|j| j.state == JobState::Done).count();
                        if finished != done.get() {
                            done.set(finished);
                            revision.set(*revision + 1);
                        }
                        jobs.set(list);
                    }
                });
            };
            tick();
            let interval = Interval::new(1000, tick);
            move || drop(interval)
        });
    }
    let shared = Shared { lang: *lang, revision: *revision, error: on_error };
    let l = *lang;
    let nav = |target: Page, icon: &'static str, th: &'static str, en: &'static str| {
        let page = page.clone();
        let class = if *page == target { "on" } else { "" };
        html! { <button class={class} onclick={Callback::from(move |_| page.set(target))}>
            <span class="nav-icon">{ ic(icon) }</span><span>{ l.t(th, en) }</span></button> }
    };
    let toggle_theme = {
        let dark = dark.clone();
        Callback::from(move |_| {
            let next = !*dark;
            if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
                let _ = storage.set_item("theme", if next { "dark" } else { "light" });
            }
            dark.set(next)
        })
    };
    let set_lang = |to: Lang| {
        let lang = lang.clone();
        Callback::from(move |_| {
            if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
                let _ = storage.set_item("lang", if to == Lang::En { "en" } else { "th" });
            }
            lang.set(to)
        })
    };
    let close_error = {
        let error = error.clone();
        Callback::from(move |_| error.set(String::new()))
    };
    html! {
        <ContextProvider<Shared> context={shared.clone()}>
        <div class={classes!("app", dark.then_some("dark"))}>
            <nav class="rail">
                <div class="brand">
                    <img class="brand-logo light" src="brand-logo.png" alt="INGODSTUDIO" />
                    <img class="brand-logo dark" src="brand-logo-dark.png" alt="INGODSTUDIO" />
                    <p class="brand-name">{"INGOD"}<i>{"AUDIO"}</i></p>
                </div>
                <p class="nav-label">{ l.t("งานเสียง", "Sound work") }</p>
                { nav(Page::Transcribe, "captions", "ถอดเสียง & ซับ", "Transcribe & Subtitles") }
                { nav(Page::Voices, "mic", "เสียงตัวละคร", "Character Voices") }
                { nav(Page::Music, "note", "เพลง & BGM", "Songs & BGM") }
                { nav(Page::Sfx, "spark", "เสียงเอฟเฟกต์", "Sound Effects") }
                <p class="nav-label">{ l.t("จัดการ", "Manage") }</p>
                { nav(Page::Library, "library", "คลังเสียง", "Library") }
                { nav(Page::Settings, "settings", "ตั้งค่า & โมเดล", "Settings & Models") }
                <div class="grow"></div>
                <div class="prefs">
                    <div class="segmented">
                        <button class={if l == Lang::Th { "on" } else { "" }} onclick={set_lang(Lang::Th)}>{"ไทย"}</button>
                        <button class={if l == Lang::En { "on" } else { "" }} onclick={set_lang(Lang::En)}>{"EN"}</button>
                    </div>
                    <button class="ghost icon-only" title={if *dark { l.t("โหมดสว่าง", "Light mode") } else { l.t("โหมดมืด", "Dark mode") }} onclick={toggle_theme}>
                        { ic(if *dark { "sun" } else { "moon" }) }</button>
                </div>
                <p class="by">{ format!("v{} · by INGODSTUDIO", ingodaudio_contracts::APP_VERSION) }</p>
            </nav>
            <main>
                if !error.is_empty() {
                    <div class="error"><span>{ (*error).clone() }</span><button class="ghost icon-only" onclick={close_error}>{ ic("close") }</button></div>
                }
                { match *page {
                    Page::Transcribe => html! { <TranscribePage /> },
                    Page::Voices => html! { <VoicesPage /> },
                    Page::Music => html! { <MusicPage /> },
                    Page::Sfx => html! { <SfxPage /> },
                    Page::Library => html! { <LibraryPage /> },
                    Page::Settings => html! { <SettingsPage /> },
                } }
            </main>
            <QueuePanel jobs={(*jobs).clone()} />
            <godo::Godo />
        </div>
        </ContextProvider<Shared>>
    }
}

// ---------------------------------------------------------------------------------------------
// Queue

#[derive(Properties, PartialEq)]
struct QueueProps {
    jobs: Vec<JobInfo>,
}

#[function_component(QueuePanel)]
fn queue_panel(props: &QueueProps) -> Html {
    let shared = use_context::<Shared>().expect("shared");
    let l = shared.lang;
    let clear = Callback::from(|_| spawn_local(async { let _ = invoke::<()>("clear_jobs", json!({})).await; }));
    html! {
        <aside class="queue">
            <h2><span class="title-icon">{ ic("queue") }{ l.t("คิวงาน", "Queue") }</span><button class="ghost small" onclick={clear}>{ l.t("ล้างที่เสร็จ", "Clear done") }</button></h2>
            if props.jobs.is_empty() { <p class="note">{ l.t("ยังไม่มีงาน งานทุกหน้ามาต่อคิวที่นี่ ทีละงาน", "No jobs yet. Every page's jobs wait here, one at a time.") }</p> }
            { for props.jobs.iter().map(|job| {
                let (class, state) = match job.state {
                    JobState::Queued => ("job", l.t("รอคิว", "waiting")),
                    JobState::Running => ("job running", l.t("กำลังทำ", "running")),
                    JobState::Done => ("job done", l.t("เสร็จ", "done")),
                    JobState::Failed => ("job failed", l.t("ไม่สำเร็จ", "failed")),
                    JobState::Cancelled => ("job", l.t("ยกเลิก", "cancelled")),
                };
                let id = job.id;
                let cancel = Callback::from(move |_| spawn_local(async move { let _ = invoke::<()>("cancel", json!({ "id": id })).await; }));
                html! {
                    <div class={class}>
                        <div class="top">
                            <b>{ &job.title }</b>
                            if matches!(job.state, JobState::Queued | JobState::Running) {
                                <button class="ghost icon-only small" title={l.t("ยกเลิก", "Cancel")} onclick={cancel}>{ ic("close") }</button>
                            }
                        </div>
                        <div class="state"><span class={classes!("badge", class.split(' ').nth(1))}>{ state }</span>{" "}<span class="note">{ &job.model }</span>
                            if job.seconds > 0.0 { <span class="note">{ format!(" · {:.1} s", job.seconds) }</span> }</div>
                        <div class="msg">{ &job.message }</div>
                        { for job.outputs.iter().take(6).map(|out| html! {
                            <div><button class="link" onclick={reveal(out.clone())}>{ with("folder", file_name(out)) }</button></div>
                        }) }
                    </div>
                }
            }) }
        </aside>
    }
}

// ---------------------------------------------------------------------------------------------
// Timeline

#[derive(Properties, PartialEq)]
struct TimelineProps {
    analysis: Analysis,
}

const SPEAKER_COLOURS: [&str; 6] = ["#78c8ff", "#f5be3c", "#5fd38d", "#ff8fb1", "#b49bff", "#ffa35c"];

#[function_component(Timeline)]
fn timeline(props: &TimelineProps) -> Html {
    let shared = use_context::<Shared>().expect("shared");
    let l = shared.lang;
    let a = &props.analysis;
    let total = a.duration_ms.max(1) as f64;
    let at = |ms: u64| format!("left:{:.3}%", ms as f64 * 100.0 / total);
    let mut names: Vec<String> = Vec::new();
    for turn in &a.speakers {
        let name = turn.character.clone().unwrap_or_else(|| turn.speaker.clone());
        if !names.contains(&name) {
            names.push(name);
        }
    }
    html! {
        <div>
            <div class="timeline">
                { for a.beats.iter().map(|ms| html! { <div class="beat" style={at(*ms)}></div> }) }
                { for a.downbeats.iter().map(|ms| html! { <div class="down" style={at(*ms)}></div> }) }
                { for a.onsets.iter().map(|ms| html! { <div class="hit" style={at(*ms)}></div> }) }
                { for a.speakers.iter().map(|t| {
                    let name = t.character.clone().unwrap_or_else(|| t.speaker.clone());
                    let colour = SPEAKER_COLOURS[names.iter().position(|n| *n == name).unwrap_or(0) % SPEAKER_COLOURS.len()];
                    let width = (t.end_ms - t.start_ms) as f64 * 100.0 / total;
                    html! { <div class="spk" title={name.clone()} style={format!("{};width:{width:.3}%;background:{colour}", at(t.start_ms))}>{ name }</div> }
                }) }
            </div>
            <div class="legend">
                <span><i style="background:#ff6f7d"></i>{ l.t("ต้นห้อง (downbeat)", "downbeat") }</span>
                <span><i style="background:#5ea4ff"></i>{"beat"}</span>
                <span><i style="background:#ff9a2e"></i>{ l.t("จุดกระแทก", "hit") }</span>
                <span>{ l.t("แถบล่าง = ผู้พูด", "bottom row = speakers") }</span>
                if let Some(bpm) = a.bpm { <span><b>{ format!("BPM {bpm:.1}") }</b></span> }
                if let Some(meter) = a.meter { <span>{ format!("{meter}/4") }</span> }
                <span>{ format!("{:.1} s", total / 1000.0) }</span>
            </div>
        </div>
    }
}

// ---------------------------------------------------------------------------------------------
// Transcribe & Subtitles

#[function_component(TranscribePage)]
fn transcribe_page() -> Html {
    let shared = use_context::<Shared>().expect("shared");
    let l = shared.lang;
    let file = use_state(String::new);
    let language = use_state(|| "th".to_string());
    let speakers = use_state(|| true);
    let script = use_state(String::new);
    let preview = use_state(|| None::<(Analysis, String)>);
    let start = {
        let (shared, file, language, speakers, script) = (shared.clone(), file.clone(), language.clone(), speakers.clone(), script.clone());
        Callback::from(move |_| {
            submit(&shared, JobRequest::Transcribe {
                file: (*file).clone(),
                language: (*language).clone(),
                speakers: *speakers,
                script: script.lines().map(String::from).collect(),
                out_dir: String::new(),
            })
        })
    };
    let analyze = {
        let (shared, file) = (shared.clone(), file.clone());
        Callback::from(move |_| submit(&shared, JobRequest::Analyze { file: (*file).clone() }))
    };
    let separate = {
        let (shared, file) = (shared.clone(), file.clone());
        Callback::from(move |_| submit(&shared, JobRequest::Separate { file: (*file).clone() }))
    };
    // The newest subtitles of this file, shown with their timeline.
    {
        let (preview, file, error) = (preview.clone(), file.clone(), shared.error.clone());
        use_effect_with((shared.revision, (*file).clone()), move |_| {
            let stem = file_name(&file).rsplit_once('.').map(|(s, _)| s.to_string()).unwrap_or_default();
            if !stem.is_empty() {
                spawn_local(async move {
                    let Ok(info) = invoke::<Value>("info", json!({})).await else { return };
                    let root = info["settings"]["library_root"].as_str().unwrap_or_default().to_string();
                    let sep = if root.contains('\\') { "\\" } else { "/" };
                    for folder in ["subtitles", "analysis"] {
                        let path = format!("{root}{sep}{folder}{sep}{stem}{sep}{stem}.analysis.json");
                        if let Ok(text) = invoke::<String>("read_text", json!({ "path": path })).await
                            && let Ok(analysis) = serde_json::from_str::<Analysis>(&text)
                        {
                            preview.set(Some((analysis, path)));
                            return;
                        }
                    }
                    let _ = error;
                    preview.set(None);
                });
            }
        });
    }
    let ready = !file.is_empty();
    html! {
        <>
        <h1 class="page-title"><span class="title-tile">{ ic("captions") }</span>{ l.t("ถอดเสียง & ทำซับ", "Transcribe & Subtitles") }</h1>
        <p class="sub">{ l.t("เลือกไฟล์เสียงหรือวิดีโอ ได้ซับ SRT / VTT / TXT พร้อมชื่อผู้พูด และแถบเวลา beat / จุดกระแทก", "Pick an audio or video file: SRT / VTT / TXT subtitles with speaker names, plus beats and hits on a timeline") }</p>
        <div class="card">
            <div class="row">
                <button class="ghost" onclick={pick("media", file.clone(), shared.error.clone())}>{ with("file", l.t("เลือกไฟล์", "Pick a file")) }</button>
                <span class="path">{ if file.is_empty() { l.t("ยังไม่ได้เลือก", "nothing picked").to_string() } else { (*file).clone() } }</span>
            </div>
            <div class="row">
                <label>{ l.t("ภาษา", "Language") }</label>
                <select onchange={let language = language.clone(); Callback::from(move |e: Event| language.set(select_value(&e)))}>
                    <option value="th" selected={*language == "th"}>{ l.t("ไทย (OpenThai Edge · CPU)", "Thai (OpenThai Edge · CPU)") }</option>
                    <option value="auto" selected={*language == "auto"}>{ l.t("ภาษาอื่น / ไม่รู้ภาษา (Qwen3-ASR)", "Other / unknown (Qwen3-ASR)") }</option>
                    <option value="en" selected={*language == "en"}>{"English"}</option>
                    <option value="zh" selected={*language == "zh"}>{"中文"}</option>
                    <option value="ja" selected={*language == "ja"}>{"日本語"}</option>
                    <option value="ko" selected={*language == "ko"}>{"한국어"}</option>
                </select>
                <label style="min-width:auto"><input type="checkbox" checked={*speakers} onchange={let s = speakers.clone(); Callback::from(move |e: Event| s.set(checked(&e)))} />{ l.t(" แยกผู้พูด + จับคู่ตัวละคร", " Find speakers and match characters") }</label>
            </div>
            <details>
                <summary class="note">{ l.t("มีบทอยู่แล้ว? วางบทที่นี่ ซับจะตามบรรทัดของบท (ไทย)", "Have the script? Paste it here and the subtitles follow its lines (Thai)") }</summary>
                <textarea placeholder={l.t("หนึ่งบรรทัดต่อหนึ่งประโยค", "One line per sentence")} value={(*script).clone()} oninput={let s = script.clone(); Callback::from(move |e: InputEvent| s.set(area_value(&e)))} />
            </details>
            <div class="row" style="margin-top:12px">
                <button class="primary" disabled={!ready} onclick={start}>{ with("captions", l.t("ถอดเสียง", "Transcribe")) }</button>
                <button class="ghost" disabled={!ready} onclick={analyze}>{ with("pulse", l.t("วิเคราะห์จังหวะ / beat / จุดกระแทก", "Analyze beats and hits")) }</button>
                <button class="ghost" disabled={!ready} onclick={separate}>{ with("split", l.t("แยกเสียงพูด / ดนตรี / เอฟเฟกต์", "Split speech / music / effects")) }</button>
            </div>
        </div>
        if let Some((analysis, path)) = (*preview).clone() {
            <div class="card">
                <h2>{ l.t("ผลล่าสุดของไฟล์นี้", "Latest result for this file") }</h2>
                <Timeline analysis={analysis.clone()} />
                <div class="row"><button class="ghost small" onclick={reveal(path.clone())}>{ with("folder", l.t("เปิดโฟลเดอร์ผลลัพธ์", "Open the result folder")) }</button></div>
                if !analysis.lines.is_empty() {
                    <table>
                        <tr><th>{ l.t("เวลา", "Time") }</th><th>{ l.t("ผู้พูด", "Speaker") }</th><th>{ l.t("ข้อความ", "Text") }</th></tr>
                        { for analysis.lines.iter().map(|line| html! {
                            <tr><td class="note">{ format!("{:.1}–{:.1}", line.start_ms as f64 / 1000.0, line.end_ms as f64 / 1000.0) }</td>
                            <td>{ line.speaker.clone().unwrap_or_default() }</td><td>{ &line.text }</td></tr>
                        }) }
                    </table>
                }
            </div>
        }
        </>
    }
}

// ---------------------------------------------------------------------------------------------
// Character Voices

#[function_component(VoicesPage)]
fn voices_page() -> Html {
    let shared = use_context::<Shared>().expect("shared");
    let l = shared.lang;
    let index = use_library(&shared);
    let selected = use_state(String::new);
    let new_name = use_state(String::new);
    let tab = use_state(|| "speak");
    let add_character = {
        let (new_name, error, selected) = (new_name.clone(), shared.error.clone(), selected.clone());
        let index = index.clone();
        Callback::from(move |_| {
            let (name, error, selected, index) = ((*new_name).clone(), error.clone(), selected.clone(), index.clone());
            let new_name = new_name.clone();
            spawn_local(async move {
                match invoke::<Character>("create_character", json!({ "name": name, "note": "" })).await {
                    Ok(c) => {
                        selected.set(c.id);
                        new_name.set(String::new());
                        if let Ok(found) = invoke::<LibraryIndex>("library", json!({})).await {
                            index.set(Some(found));
                        }
                    }
                    Err(e) => error.emit(e),
                }
            });
        })
    };
    let characters = index.as_ref().map(|i| i.characters.clone()).unwrap_or_default();
    let current = characters.iter().find(|c| c.character.id == *selected).cloned().or_else(|| characters.first().cloned());
    html! {
        <>
        <h1 class="page-title"><span class="title-tile">{ ic("mic") }</span>{ l.t("เสียงตัวละคร", "Character Voices") }</h1>
        <p class="sub">{ l.t("ตัวละครละหนึ่งเสียง Master (★) ทุกบรรทัดของตัวละครพูดด้วยเสียงนี้ และแอปอื่นอ่านได้จากคลัง", "One master voice (★) per character: every line copies it, and other apps read it from the library") }</p>
        <div class="split">
            <div class="card chars">
                <h2>{ l.t("ตัวละคร", "Characters") }</h2>
                { for characters.iter().map(|c| {
                    let id = c.character.id.clone();
                    let on = current.as_ref().is_some_and(|x| x.character.id == id);
                    let master = c.voices.iter().find(|v| v.master).map(|v| v.label.clone());
                    let selected = selected.clone();
                    html! { <button class={classes!("ghost", on.then_some("on"))} onclick={Callback::from(move |_| selected.set(id.clone()))}>
                        { format!("{} {}", c.character.id, c.character.name) }<br/>
                        <span class="note master-line">{ match master { Some(m) => with("star", m), None => html! { l.t("ยังไม่มีเสียง", "no voice yet") } } }</span>
                    </button> }
                }) }
                <div class="row" style="margin-top:10px">
                    <input type="text" style="min-width:0" placeholder={l.t("ชื่อตัวละครใหม่", "New character name")} value={(*new_name).clone()} oninput={let n = new_name.clone(); Callback::from(move |e: InputEvent| n.set(text_value(&e)))} />
                    <button class="primary icon-only" title={l.t("เพิ่มตัวละคร", "Add character")} disabled={new_name.trim().is_empty()} onclick={add_character}>{ ic("plus") }</button>
                </div>
            </div>
            <div>
            if let Some(c) = current {
                <div class="card">
                    <h2>{ format!("{} · {}", c.character.id, c.character.name) }</h2>
                    <div class="list">
                    { for c.voices.iter().map(|v| {
                        let (id, label) = (c.character.id.clone(), v.label.clone());
                        let error = shared.error.clone();
                        let index = index.clone();
                        let make_master = Callback::from(move |_| {
                            let (id, label, error, index) = (id.clone(), label.clone(), error.clone(), index.clone());
                            spawn_local(async move {
                                if let Err(e) = invoke::<()>("set_master", json!({ "character": id, "label": label })).await { error.emit(e); }
                                if let Ok(found) = invoke::<LibraryIndex>("library", json!({})).await { index.set(Some(found)); }
                            });
                        });
                        html! { <div class="item">
                            <div class="top"><span class={classes!("title", v.master.then_some("master-line"))}>{ if v.master { ic("star") } else { Html::default() } }{ &v.label }
                                if v.master { <span class="badge gold">{"Master"}</span> }</span>
                                <span>
                                if !v.master { <button class="ghost small" onclick={make_master}>{ with("star", l.t("ตั้งเป็น Master", "Make master")) }</button> }
                                {" "}<button class="ghost icon-only small" title={l.t("เปิดโฟลเดอร์", "Open folder")} onclick={reveal(v.file.clone())}>{ ic("folder") }</button></span></div>
                            <div class="note">{ &v.ref_text }</div>
                            <div class="note">{ v.card.consent.as_ref().map(|c| format!("{}: {}", l.t("สิทธิ์เสียง", "voice rights"), c.owner)).unwrap_or_default() }</div>
                            <audio controls=true src={asset_url(&v.file)} />
                        </div> }
                    }) }
                    </div>
                </div>
                <div class="tabs">
                    <button class={if *tab == "speak" { "on" } else { "" }} onclick={let t = tab.clone(); Callback::from(move |_| t.set("speak"))}>{ with("play", l.t("พูดบท", "Speak lines")) }</button>
                    <button class={if *tab == "design" { "on" } else { "" }} onclick={let t = tab.clone(); Callback::from(move |_| t.set("design"))}>{ with("wand", l.t("ออกแบบเสียงใหม่", "Design a voice")) }</button>
                    <button class={if *tab == "clone" { "on" } else { "" }} onclick={let t = tab.clone(); Callback::from(move |_| t.set("clone"))}>{ with("copy", l.t("โคลนจากไฟล์", "Clone from a file")) }</button>
                </div>
                { match *tab {
                    "design" => html! { <DesignForm character={c.character.id.clone()} /> },
                    "clone" => html! { <CloneForm character={c.character.id.clone()} /> },
                    _ => html! { <SpeakForm character={c.character.id.clone()} voices={c.voices.iter().map(|v| v.label.clone()).collect::<Vec<_>>()} /> },
                } }
                if !c.lines.is_empty() {
                    <div class="card"><h2>{ l.t("บรรทัดที่พูดแล้ว", "Spoken lines") }</h2><div class="list">
                    { for c.lines.iter().rev().take(30).map(|line| html! { <div class="item">
                        <div class="top"><span>{ &line.card.text }</span><span class="note">{ line.card.tags.join(" · ") }</span></div>
                        <audio controls=true src={asset_url(&line.path)} />
                    </div> }) }
                    </div></div>
                }
            } else {
                <div class="card"><p class="note">{ l.t("เพิ่มตัวละครทางซ้ายก่อน", "Add a character on the left first") }</p></div>
            }
            </div>
        </div>
        </>
    }
}

#[derive(Properties, PartialEq)]
struct CharacterProps {
    character: String,
    #[prop_or_default]
    voices: Vec<String>,
}

#[function_component(SpeakForm)]
fn speak_form(props: &CharacterProps) -> Html {
    let shared = use_context::<Shared>().expect("shared");
    let l = shared.lang;
    let lines = use_state(String::new);
    let engine = use_state(|| "auto".to_string());
    let voice = use_state(String::new);
    let go = {
        let (shared, lines, engine, voice, character) = (shared.clone(), lines.clone(), engine.clone(), voice.clone(), props.character.clone());
        Callback::from(move |_| {
            submit(&shared, JobRequest::Speak {
                character: character.clone(),
                voice: if voice.is_empty() { None } else { Some((*voice).clone()) },
                lines: lines.lines().map(String::from).filter(|l| !l.trim().is_empty()).collect(),
                engine: (*engine).clone(),
            })
        })
    };
    html! { <div class="card">
        <textarea placeholder={l.t("บทพูด หนึ่งบรรทัดต่อหนึ่งไฟล์เสียง", "Lines, one sound file per line")} value={(*lines).clone()} oninput={let s = lines.clone(); Callback::from(move |e: InputEvent| s.set(area_value(&e)))} />
        <div class="row" style="margin-top:10px">
            <label>{ l.t("เครื่องเสียง", "Voice engine") }</label>
            <select onchange={let e2 = engine.clone(); Callback::from(move |e: Event| e2.set(select_value(&e)))}>
                <option value="auto" selected={*engine == "auto"}>{ l.t("อัตโนมัติ (ไทย → Drama-3 ถ้าพร้อม)", "Auto (Thai → Drama-3 when ready)") }</option>
                <option value="drama3" selected={*engine == "drama3"}>{"Drama-3 Thai"}</option>
                <option value="voxcpm2" selected={*engine == "voxcpm2"}>{"VoxCPM2"}</option>
            </select>
            <label style="min-width:auto">{ l.t("เสียง", "Voice") }</label>
            <select onchange={let v = voice.clone(); Callback::from(move |e: Event| v.set(select_value(&e)))}>
                <option value="" selected={voice.is_empty()}>{"★ Master"}</option>
                { for props.voices.iter().map(|v| html! { <option value={v.clone()} selected={*voice == *v}>{ v }</option> }) }
            </select>
            <button class="primary" disabled={lines.trim().is_empty()} onclick={go}>{ with("play", l.t("พูดบท", "Speak")) }</button>
        </div>
        <p class="note">{ l.t("ภาษาไทยถูกถอดกลับมาเทียบทุกบรรทัด ถ้าคำไม่ตรงจะทำใหม่ และวัดว่าเสียงยังเหมือน Master (voice_match)", "Thai lines are heard back and remade when the words are wrong; each line's likeness to the master is measured (voice_match)") }</p>
    </div> }
}

#[function_component(DesignForm)]
fn design_form(props: &CharacterProps) -> Html {
    let shared = use_context::<Shared>().expect("shared");
    let l = shared.lang;
    let label = use_state(|| "v1".to_string());
    let description = use_state(String::new);
    let sample = use_state(String::new);
    let go = {
        let (shared, label, description, sample, character) = (shared.clone(), label.clone(), description.clone(), sample.clone(), props.character.clone());
        Callback::from(move |_| {
            submit(&shared, JobRequest::DesignVoice {
                character: character.clone(),
                label: (*label).clone(),
                description: (*description).clone(),
                sample_text: (*sample).clone(),
                seed: None,
            })
        })
    };
    html! { <div class="card">
        <div class="row"><label>{ l.t("ชื่อเสียง", "Voice label") }</label><input type="text" value={(*label).clone()} oninput={let s = label.clone(); Callback::from(move |e: InputEvent| s.set(text_value(&e)))} /></div>
        <div class="row"><label>{ l.t("บรรยายเสียง", "Describe the voice") }</label><input type="text" placeholder={l.t("เช่น ชายชรา เสียงทุ้ม พูดช้า ใจดี", "e.g. elderly man, deep voice, speaks slowly, kind")} value={(*description).clone()} oninput={let s = description.clone(); Callback::from(move |e: InputEvent| s.set(text_value(&e)))} /></div>
        <div class="row"><label>{ l.t("ประโยคตัวอย่าง", "Sample line") }</label><input type="text" value={(*sample).clone()} oninput={let s = sample.clone(); Callback::from(move |e: InputEvent| s.set(text_value(&e)))} /></div>
        <button class="primary" disabled={description.trim().is_empty() || sample.trim().is_empty()} onclick={go}>{ with("wand", l.t("สร้างเสียง (VoxCPM2)", "Make the voice (VoxCPM2)")) }</button>
    </div> }
}

#[function_component(CloneForm)]
fn clone_form(props: &CharacterProps) -> Html {
    let shared = use_context::<Shared>().expect("shared");
    let l = shared.lang;
    let label = use_state(|| "v1".to_string());
    let file = use_state(String::new);
    let text = use_state(String::new);
    let owner = use_state(String::new);
    let agree = use_state(|| false);
    let go = {
        let (shared, label, file, text, owner, character) = (shared.clone(), label.clone(), file.clone(), text.clone(), owner.clone(), props.character.clone());
        Callback::from(move |_| {
            submit(&shared, JobRequest::CloneVoice {
                character: character.clone(),
                label: (*label).clone(),
                file: (*file).clone(),
                ref_text: (*text).clone(),
                consent_owner: (*owner).clone(),
            })
        })
    };
    let ready = !file.is_empty() && !text.trim().is_empty() && !owner.trim().is_empty() && *agree;
    html! { <div class="card">
        <div class="row"><label>{ l.t("ชื่อเสียง", "Voice label") }</label><input type="text" value={(*label).clone()} oninput={let s = label.clone(); Callback::from(move |e: InputEvent| s.set(text_value(&e)))} /></div>
        <div class="row"><button class="ghost" onclick={pick("media", file.clone(), shared.error.clone())}>{ with("file", l.t("ไฟล์เสียงต้นแบบ (3–60 วินาที)", "Recording (3–60 s)")) }</button><span class="path">{ (*file).clone() }</span></div>
        <div class="row"><label>{ l.t("คำที่พูดในไฟล์", "Words said in it") }</label><input type="text" value={(*text).clone()} oninput={let s = text.clone(); Callback::from(move |e: InputEvent| s.set(text_value(&e)))} /></div>
        <div class="row"><label>{ l.t("เสียงของใคร", "Whose voice") }</label><input type="text" placeholder={l.t("เช่น เสียงตัวเอง / ชื่อนักพากย์ที่ยินยอม", "e.g. my own voice / the actor who agreed")} value={(*owner).clone()} oninput={let s = owner.clone(); Callback::from(move |e: InputEvent| s.set(text_value(&e)))} /></div>
        <div class="row"><label style="min-width:auto"><input type="checkbox" checked={*agree} onchange={let a = agree.clone(); Callback::from(move |e: Event| a.set(checked(&e)))} />
            { l.t(" ยืนยันว่าเป็นเสียงของตัวเอง หรือเจ้าของเสียงยินยอมแล้ว และจะไม่ใช้แอบอ้าง หลอกลวง", " This is my own voice, or its owner agreed; it will not be used to impersonate or deceive") }</label></div>
        <button class="primary" disabled={!ready} onclick={go}>{ with("plus", l.t("เพิ่มเสียงนี้", "Add this voice")) }</button>
    </div> }
}

// ---------------------------------------------------------------------------------------------
// Songs & BGM, Sound Effects

#[derive(Properties, PartialEq)]
struct SoundsProps {
    kinds: Vec<SoundKind>,
}

#[function_component(RecentSounds)]
fn recent_sounds(props: &SoundsProps) -> Html {
    let shared = use_context::<Shared>().expect("shared");
    let l = shared.lang;
    let index = use_library(&shared);
    let sounds: Vec<SoundEntry> = index.as_ref().map(|i| i.sounds.iter().filter(|s| props.kinds.contains(&s.card.kind)).take(20).cloned().collect()).unwrap_or_default();
    html! { <div class="card"><h2>{ l.t("ล่าสุด", "Recent") }</h2><div class="list">
        if sounds.is_empty() { <p class="note">{ l.t("ยังไม่มี", "Nothing yet") }</p> }
        { for sounds.iter().map(|s| html! { <SoundItem sound={s.clone()} /> }) }
    </div></div> }
}

#[derive(Properties, PartialEq)]
struct SoundProps {
    sound: SoundEntry,
}

#[function_component(SoundItem)]
fn sound_item(props: &SoundProps) -> Html {
    let shared = use_context::<Shared>().expect("shared");
    let l = shared.lang;
    let s = &props.sound;
    let generator = s.card.generator.as_ref();
    let analyze = {
        let (shared, path) = (shared.clone(), s.path.clone());
        Callback::from(move |_| submit(&shared, JobRequest::Analyze { file: path.clone() }))
    };
    let trash = {
        let (path, error) = (s.path.clone(), shared.error.clone());
        Callback::from(move |_| {
            let (path, error) = (path.clone(), error.clone());
            spawn_local(async move { if let Err(e) = invoke::<()>("trash", json!({ "path": path })).await { error.emit(e); } });
        })
    };
    html! { <div class="item">
        <div class="top">
            <span class="title">{ &s.card.title }</span>
            <span>
                <span class="badge">{ format!("{:.1} s", s.card.duration_s) }</span>{" "}
                if let Some(g) = generator { <span class="badge" title={g.license.clone()}>{ &g.model }</span> }{" "}
                <button class="ghost small" onclick={analyze}>{ with("pulse", l.t("วิเคราะห์", "Analyze")) }</button>{" "}
                <button class="ghost icon-only small" title={l.t("เปิดโฟลเดอร์", "Open folder")} onclick={reveal(s.path.clone())}>{ ic("folder") }</button>{" "}
                <button class="ghost icon-only small danger" title={l.t("ย้ายไปถังขยะของคลัง", "Move to the library's trash")} onclick={trash}>{ ic("trash") }</button>
            </span>
        </div>
        if let Some(g) = generator { <div class="note">{ &g.prompt }</div> }
        <audio controls=true src={asset_url(&s.path)} />
        if let Some(a) = &s.card.analysis { <Timeline analysis={a.clone()} /> }
    </div> }
}

#[function_component(MusicPage)]
fn music_page() -> Html {
    let shared = use_context::<Shared>().expect("shared");
    let l = shared.lang;
    let bgm = use_state(|| false);
    let prompt = use_state(String::new);
    let lyrics = use_state(String::new);
    let seconds = use_state(|| 60.0_f32);
    let model = use_state(|| "ace-step-xl-sft".to_string());
    let title = use_state(String::new);
    let go = {
        let (shared, bgm, prompt, lyrics, seconds, model, title) = (shared.clone(), bgm.clone(), prompt.clone(), lyrics.clone(), seconds.clone(), model.clone(), title.clone());
        Callback::from(move |_| {
            submit(&shared, JobRequest::Music {
                prompt: (*prompt).clone(),
                lyrics: (*lyrics).clone(),
                duration_s: *seconds,
                model: (*model).clone(),
                bgm: *bgm,
                seed: None,
                title: (*title).clone(),
            })
        })
    };
    html! { <>
        <h1 class="page-title"><span class="title-tile">{ ic("note") }</span>{ l.t("เพลง & BGM", "Songs & BGM") }</h1>
        <p class="sub">{ l.t("ACE-Step 1.5 XL SFT ตัวเดียวทำทั้งเพลงมีเนื้อร้องและ BGM · ทุกเพลงจับ BPM และ beat ให้อัตโนมัติ", "One model, ACE-Step 1.5 XL SFT, makes songs and BGM · every track gets its BPM and beats") }</p>
        <div class="card">
            <div class="tabs">
                <button class={if !*bgm { "on" } else { "" }} onclick={let b = bgm.clone(); Callback::from(move |_| b.set(false))}>{ l.t("เพลงมีเนื้อร้อง", "Song with lyrics") }</button>
                <button class={if *bgm { "on" } else { "" }} onclick={let b = bgm.clone(); Callback::from(move |_| b.set(true))}>{ l.t("BGM (ไม่มีเสียงร้อง)", "BGM (no vocals)") }</button>
            </div>
            <div class="row"><label>{ l.t("ชื่อ", "Title") }</label><input type="text" value={(*title).clone()} oninput={let s = title.clone(); Callback::from(move |e: InputEvent| s.set(text_value(&e)))} /></div>
            <div class="row"><label>{ l.t("แนวเพลง", "Style") }</label><input type="text" placeholder={l.t("เช่น Thai pop ballad, female vocal, piano, warm", "e.g. Thai pop ballad, female vocal, piano, warm")} value={(*prompt).clone()} oninput={let s = prompt.clone(); Callback::from(move |e: InputEvent| s.set(text_value(&e)))} /></div>
            if !*bgm {
                <textarea placeholder={"[verse]\n...\n[chorus]\n..."} value={(*lyrics).clone()} oninput={let s = lyrics.clone(); Callback::from(move |e: InputEvent| s.set(area_value(&e)))} />
            }
            <div class="row" style="margin-top:10px">
                <label>{ l.t("ความยาว (วินาที)", "Length (s)") }</label>
                <input type="number" min="5" max="300" value={seconds.to_string()} onchange={let s = seconds.clone(); Callback::from(move |e: Event| s.set(input_value(&e).parse().unwrap_or(60.0)))} />
                <label style="min-width:auto">{ l.t("โมเดล", "Model") }</label>
                <select onchange={let m = model.clone(); Callback::from(move |e: Event| m.set(select_value(&e)))}>
                    <option value="ace-step-xl-sft" selected={*model == "ace-step-xl-sft"}>{"ACE-Step 1.5 XL SFT"}</option>
                    <option value="yue2" selected={*model == "yue2"}>{ l.t("YuE2 (ถ้าวางไฟล์เองแล้ว · ใช้ในฐานะบุคคล)", "YuE2 (if you put it there · individuals only)") }</option>
                </select>
                <button class="primary" disabled={prompt.trim().is_empty()} onclick={go}>{ with("note", l.t("สร้าง", "Make")) }</button>
            </div>
        </div>
        <RecentSounds kinds={vec![SoundKind::Song, SoundKind::Bgm]} />
    </> }
}

#[function_component(SfxPage)]
fn sfx_page() -> Html {
    let shared = use_context::<Shared>().expect("shared");
    let l = shared.lang;
    let prompt = use_state(String::new);
    let seconds = use_state(|| 4.0_f32);
    let model = use_state(|| "sa3-small-sfx".to_string());
    let takes = use_state(|| 2_u32);
    let title = use_state(String::new);
    let go = {
        let (shared, prompt, seconds, model, takes, title) = (shared.clone(), prompt.clone(), seconds.clone(), model.clone(), takes.clone(), title.clone());
        Callback::from(move |_| {
            submit(&shared, JobRequest::Sfx { prompt: (*prompt).clone(), duration_s: *seconds, model: (*model).clone(), takes: *takes, seed: None, title: (*title).clone() })
        })
    };
    html! { <>
        <h1 class="page-title"><span class="title-tile">{ ic("spark") }</span>{ l.t("เสียงเอฟเฟกต์", "Sound Effects") }</h1>
        <p class="sub">{ l.t("Stable Audio 3: Small-SFX เร็วกว่าเวลาจริงแม้ใช้ CPU · Medium สำหรับการ์ดแรง บรรยายเป็นภาษาอังกฤษจะได้ผลดีที่สุด", "Stable Audio 3: Small-SFX is faster than real time even on a CPU · Medium for strong GPUs. English prompts work best") }</p>
        <div class="card">
            <div class="row"><label>{ l.t("ชื่อ", "Title") }</label><input type="text" value={(*title).clone()} oninput={let s = title.clone(); Callback::from(move |e: InputEvent| s.set(text_value(&e)))} /></div>
            <div class="row"><label>{ l.t("บรรยายเสียง", "Describe it") }</label><input type="text" placeholder={"a heavy wooden door slams shut, short reverb, no music"} value={(*prompt).clone()} oninput={let s = prompt.clone(); Callback::from(move |e: InputEvent| s.set(text_value(&e)))} /></div>
            <div class="row">
                <label>{ l.t("ความยาว (วินาที)", "Length (s)") }</label>
                <input type="number" min="0.5" max="120" step="0.5" value={seconds.to_string()} onchange={let s = seconds.clone(); Callback::from(move |e: Event| s.set(input_value(&e).parse().unwrap_or(4.0)))} />
                <label style="min-width:auto">{ l.t("จำนวนเทค", "Takes") }</label>
                <input type="number" min="1" max="8" value={takes.to_string()} onchange={let s = takes.clone(); Callback::from(move |e: Event| s.set(input_value(&e).parse().unwrap_or(1)))} />
                <select onchange={let m = model.clone(); Callback::from(move |e: Event| m.set(select_value(&e)))}>
                    <option value="sa3-small-sfx" selected={*model == "sa3-small-sfx"}>{"Small-SFX"}</option>
                    <option value="sa3-medium" selected={*model == "sa3-medium"}>{"Medium"}</option>
                </select>
                <button class="primary" disabled={prompt.trim().is_empty()} onclick={go}>{ with("spark", l.t("สร้าง", "Make")) }</button>
            </div>
        </div>
        <RecentSounds kinds={vec![SoundKind::Sfx]} />
    </> }
}

// ---------------------------------------------------------------------------------------------
// Library

#[function_component(LibraryPage)]
fn library_page() -> Html {
    let shared = use_context::<Shared>().expect("shared");
    let l = shared.lang;
    let index = use_library(&shared);
    let filter = use_state(|| None::<SoundKind>);
    let Some(index) = (*index).clone() else { return html! { <p class="note">{"…"}</p> } };
    let kinds = [(None, l.t("ทั้งหมด", "All")), (Some(SoundKind::Song), l.t("เพลง", "Songs")), (Some(SoundKind::Bgm), "BGM"), (Some(SoundKind::Sfx), "SFX"), (Some(SoundKind::Stem), l.t("แยกเสียง", "Stems"))];
    html! { <>
        <h1 class="page-title"><span class="title-tile">{ ic("library") }</span>{ l.t("คลังเสียง", "Sound Library") }</h1>
        <p class="sub">{ l.t("ทุกไฟล์มีบัตร .json ข้างไฟล์ และ library-index.json รวมทุกอย่างให้แอปอื่น (เช่น INGODVDO) อ่าน", "Every file has a .json card beside it, and library-index.json lists everything for other apps such as INGODVDO") }</p>
        <div class="card">
            <div class="row"><span class="path">{ &index.root }</span><button class="ghost small" onclick={reveal(index.root.clone())}>{ with("folder", l.t("เปิดโฟลเดอร์", "Open folder")) }</button></div>
            <h2>{ l.t("ตัวละคร และเสียง Master", "Characters and their master voice") }</h2>
            <table>
                <tr><th>{"ID"}</th><th>{ l.t("ชื่อ", "Name") }</th><th>{"★ Master"}</th><th>{ l.t("เสียง", "Voices") }</th><th>{ l.t("บรรทัด", "Lines") }</th></tr>
                { for index.characters.iter().map(|c| {
                    let master = c.voices.iter().find(|v| v.master);
                    html! { <tr><td>{ &c.character.id }</td><td>{ &c.character.name }</td>
                        <td>{ master.map(|m| m.label.clone()).unwrap_or_else(|| "-".into()) }
                            if let Some(m) = master { <audio controls=true src={asset_url(&m.file)} /> }</td>
                        <td>{ c.voices.len() }</td><td>{ c.lines.len() }</td></tr> }
                }) }
            </table>
        </div>
        <div class="tabs">
            { for kinds.iter().map(|(kind, name)| {
                let (filter2, kind) = (filter.clone(), *kind);
                html! { <button class={if *filter == kind { "on" } else { "" }} onclick={Callback::from(move |_| filter2.set(kind))}>{ *name }</button> }
            }) }
        </div>
        <div class="list">
            { for index.sounds.iter().filter(|s| filter.is_none_or(|k| s.card.kind == k)).map(|s| html! { <SoundItem sound={s.clone()} /> }) }
        </div>
    </> }
}

// ---------------------------------------------------------------------------------------------
// Settings & Models

#[function_component(SettingsPage)]
fn settings_page() -> Html {
    let shared = use_context::<Shared>().expect("shared");
    let l = shared.lang;
    let info = use_state(|| None::<Value>);
    let settings = use_state(|| None::<Settings>);
    let models = use_state(Vec::<ModelEntry>::new);
    let installs = use_state(|| Value::Null);
    let saved = use_state(|| false);
    let reload = {
        let (info, settings, models, error) = (info.clone(), settings.clone(), models.clone(), shared.error.clone());
        Callback::from(move |_: ()| {
            let (info, settings, models, error) = (info.clone(), settings.clone(), models.clone(), error.clone());
            spawn_local(async move {
                match invoke::<Value>("info", json!({})).await {
                    Ok(found) => {
                        settings.set(serde_json::from_value(found["settings"].clone()).ok());
                        info.set(Some(found));
                    }
                    Err(e) => error.emit(e),
                }
                if let Ok(list) = invoke::<Vec<ModelEntry>>("models_list", json!({})).await {
                    models.set(list);
                }
            });
        })
    };
    {
        let reload = reload.clone();
        use_effect_with((), move |_| reload.emit(()));
    }
    // Download progress while any download runs.
    {
        let (installs, reload) = (installs.clone(), reload.clone());
        use_effect_with((), move |_| {
            let busy = std::rc::Rc::new(std::cell::Cell::new(false));
            let interval = Interval::new(1000, move || {
                let (installs, reload, busy) = (installs.clone(), reload.clone(), busy.clone());
                spawn_local(async move {
                    if let Ok(found) = invoke::<Value>("installs", json!({})).await {
                        let running = found.as_object().is_some_and(|m| !m.is_empty());
                        if busy.get() && !running {
                            reload.emit(());
                        }
                        busy.set(running);
                        installs.set(found);
                    }
                });
            });
            move || drop(interval)
        });
    }
    let Some(current) = (*settings).clone() else { return html! { <p class="note">{"…"}</p> } };
    let save = {
        let (settings, error, saved, reload) = (settings.clone(), shared.error.clone(), saved.clone(), reload.clone());
        Callback::from(move |_| {
            let (value, error, saved, reload) = ((*settings).clone(), error.clone(), saved.clone(), reload.clone());
            spawn_local(async move {
                match invoke::<()>("save_settings", json!({ "settings": value })).await {
                    Ok(()) => {
                        saved.set(true);
                        reload.emit(());
                    }
                    Err(e) => error.emit(e),
                }
            });
        })
    };
    let edit = |change: fn(&mut Settings, String)| {
        let settings = settings.clone();
        let saved = saved.clone();
        Callback::from(move |value: String| {
            if let Some(mut s) = (*settings).clone() {
                change(&mut s, value);
                settings.set(Some(s));
                saved.set(false);
            }
        })
    };
    let folder_row = |label: &'static str, value: String, change: Callback<String>, error: Callback<String>| {
        let picker = {
            let change = change.clone();
            Callback::from(move |_| {
                let (change, error) = (change.clone(), error.clone());
                spawn_local(async move {
                    match invoke::<Option<String>>("pick_folder", json!({})).await {
                        Ok(Some(path)) => change.emit(path),
                        Ok(None) => {}
                        Err(e) => error.emit(e),
                    }
                });
            })
        };
        html! { <div class="row"><label>{ label }</label>
            <input type="text" value={value} oninput={Callback::from(move |e: InputEvent| change.emit(text_value(&e)))} />
            <button class="ghost icon-only" onclick={picker}>{ ic("folder") }</button></div> }
    };
    let hw: Option<Hardware> = info.as_ref().and_then(|i| serde_json::from_value(i["hardware"].clone()).ok());
    let runtime = info.as_ref().and_then(|i| i["runtime"].as_str().map(String::from));
    let install = |id: String| {
        let error = shared.error.clone();
        Callback::from(move |_| {
            let (id, error) = (id.clone(), error.clone());
            spawn_local(async move { if let Err(e) = invoke::<()>("install", json!({ "id": id })).await { error.emit(e); } });
        })
    };
    let open = |url: String| Callback::from(move |_| { let url = url.clone(); spawn_local(async move { let _ = invoke::<()>("open_url", json!({ "url": url })).await; }); });
    let progress = |id: &str| -> Html {
        let entry = &installs[id];
        if entry.is_null() {
            return html! {};
        }
        let error = entry["error"].as_str().unwrap_or_default();
        if !error.is_empty() {
            return html! { <div class="error">{ error }</div> };
        }
        let (got, total) = (entry["got"].as_f64().unwrap_or(0.0), entry["total"].as_f64().unwrap_or(0.0));
        let percent = if total > 0.0 { got * 100.0 / total } else { 0.0 };
        html! { <div class="progress"><div style={format!("width:{percent:.1}%")}></div></div> }
    };
    let accept = |which: &'static str| {
        let (settings, saved) = (settings.clone(), saved.clone());
        Callback::from(move |e: Event| {
            if let Some(mut s) = (*settings).clone() {
                let when = checked(&e).then(|| js_sys::Date::new_0().to_iso_string().as_string().unwrap_or_default());
                if which == "drama3" { s.accepted.drama3 = when } else { s.accepted.yue2 = when }
                settings.set(Some(s));
                saved.set(false);
            }
        })
    };
    html! { <>
        <h1 class="page-title"><span class="title-tile">{ ic("settings") }</span>{ l.t("ตั้งค่า & โมเดล", "Settings & Models") }</h1>
        <p class="sub">{ l.t("โมเดลอยู่ในโฟลเดอร์ Models ร่วม (โครงเดียวกับ INGODVDO) ตัวที่มีอยู่แล้วใช้ได้เลย ไม่โหลดซ้ำ", "Models live in one shared Models folder (the INGODVDO layout); files already there are used, never downloaded twice") }</p>
        if let Some(hw) = hw {
            <div class="card"><h2>{ l.t("เครื่องนี้", "This machine") }</h2>
                <div>{ format!("CPU: {} · {} threads · RAM {:.0} GB", hw.cpu, hw.cores, hw.ram_gb) }</div>
                <div>{ format!("GPU: {}", if hw.gpus.is_empty() { "-".to_string() } else { hw.gpus.iter().map(|g| format!("{} ({:.0} GB)", g.name, g.vram_gb)).collect::<Vec<_>>().join(", ") }) }</div>
                <div class="note">{ match hw.tier {
                    Tier::Cpu => l.t("ระดับ: CPU อย่างเดียว — ถอดเสียง ซับ วิเคราะห์ SFX Small ได้เร็ว · เสียงพูด VoxCPM2 ช้ากว่าเวลาจริง · เพลงช้ามาก", "Tier: CPU only — transcription, subtitles, analysis and Small-SFX are quick · VoxCPM2 speech is slower than real time · music is very slow"),
                    Tier::Low => l.t("ระดับ: การ์ด 4–7 GB — เสียงพูดบนการ์ด Drama-3 Any GPU ได้ · เพลง XL ต้องใช้ CPU (ช้า)", "Tier: 4–7 GB GPU — speech on the GPU, Drama-3 Any GPU · XL music falls back to the CPU (slow)"),
                    Tier::Mid => l.t("ระดับ: การ์ด 8–11 GB — ทุกอย่างยกเว้นเพลง XL และ Drama-3 Max", "Tier: 8–11 GB GPU — everything except XL music and Drama-3 Max"),
                    Tier::High => l.t("ระดับ: การ์ด 12 GB ขึ้นไป — ใช้ได้ทุกโมเดล", "Tier: 12 GB GPU or more — every model"),
                } }</div>
            </div>
        }
        <div class="card"><h2>{ l.t("โฟลเดอร์", "Folders") }</h2>
            { folder_row(l.t("Models", "Models"), current.models_root.clone(), edit(|s, v| s.models_root = v), shared.error.clone()) }
            { folder_row(l.t("คลังเสียง", "Library"), current.library_root.clone(), edit(|s, v| s.library_root = v), shared.error.clone()) }
            <div class="row"><label>{"FFmpeg"}</label><input type="text" placeholder="ffmpeg" value={current.ffmpeg.clone()} oninput={let e = edit(|s, v| s.ffmpeg = v); Callback::from(move |ev: InputEvent| e.emit(text_value(&ev)))} /></div>
            <div class="row"><label>{ l.t("ใช้", "Run on") }</label>
                <select onchange={let e = edit(|s, v| s.device = match v.as_str() { "cpu" => Device::Cpu, "gpu" => Device::Gpu, _ => Device::Auto }); Callback::from(move |ev: Event| e.emit(select_value(&ev)))}>
                    <option value="auto" selected={current.device == Device::Auto}>{ l.t("อัตโนมัติ", "Auto") }</option>
                    <option value="cpu" selected={current.device == Device::Cpu}>{"CPU"}</option>
                    <option value="gpu" selected={current.device == Device::Gpu}>{"GPU"}</option>
                </select>
                <label style="min-width:auto">{"Drama-3 Thai"}</label>
                <select onchange={let e = edit(|s, v| s.drama_edition = if v == "max" { DramaEdition::Max } else { DramaEdition::AnyGpu }); Callback::from(move |ev: Event| e.emit(select_value(&ev)))}>
                    <option value="any_gpu" selected={current.drama_edition == DramaEdition::AnyGpu}>{"Any GPU (4 GB+)"}</option>
                    <option value="max" selected={current.drama_edition == DramaEdition::Max}>{"Max (12 GB+)"}</option>
                </select>
            </div>
            <div class="row"><label style="min-width:auto"><input type="checkbox" checked={current.accepted.drama3.is_some()} onchange={accept("drama3")} />
                { l.t(" ยอมรับเงื่อนไข Drama-3 (Fish Audio Community License): ใช้เสียงตัวเองหรือที่ยินยอม ไม่แอบอ้าง ไม่นำผลไปฝึกโมเดลเสียง รายได้ต่ำกว่า 500K USD", " Accept the Drama-3 terms (Fish Audio Community License): own or consented voices, no impersonation, no training voice models on outputs, revenue below USD 500K") }</label></div>
            <div class="row"><label style="min-width:auto"><input type="checkbox" checked={current.accepted.yue2.is_some()} onchange={accept("yue2")} />
                { l.t(" ยอมรับเงื่อนไข YuE2 (CC BY-NC 4.0 + สิทธิ์ครีเอเตอร์บุคคล): ใช้ในฐานะบุคคล บริษัทต้องขอไลเซนส์เอง", " Accept the YuE2 terms (CC BY-NC 4.0 + individual creator permission): as an individual; companies need their own license") }</label></div>
            <div class="row"><button class="primary" onclick={save.clone()}>{ with("check", l.t("บันทึก", "Save")) }</button>
                if *saved { <span class="badge ok">{ l.t("บันทึกแล้ว", "saved") }</span> }</div>
        </div>
        <godo::BrainCard settings={current.clone()} saved={*saved} save={save.clone()} change={{
            let (settings, saved) = (settings.clone(), saved.clone());
            Callback::from(move |brain: BrainSettings| {
                if let Some(mut s) = (*settings).clone() {
                    s.brain = brain;
                    settings.set(Some(s));
                    saved.set(false);
                }
            })
        }} />
        <div class="card"><h2>{"audio.cpp runtime"}</h2>
            <div class="row">{ match &runtime {
                Some(path) => html! { <><span class="badge ok">{ ic("check") }</span><span class="path">{ path }</span></> },
                None => html! { <button class="primary" onclick={install("runtime".into())}>{ with("download", l.t("ติดตั้ง audio.cpp (58 MB)", "Install audio.cpp (58 MB)")) }</button> },
            } }</div>
            { progress("runtime") }
            <p class="note">{ l.t("ชุดเดียวรันได้ทั้ง CPU และการ์ดจอ NVIDIA / AMD / Intel (Vulkan)", "One build runs on the CPU and on NVIDIA / AMD / Intel GPUs (Vulkan)") }</p>
        </div>
        <div class="card"><h2>{ l.t("โมเดล", "Models") }</h2>
            <table>
                <tr><th>{ l.t("โมเดล", "Model") }</th><th>{ l.t("ใช้ทำ", "Does") }</th><th>{ l.t("ไลเซนส์", "License") }</th><th>{ l.t("ขนาด", "Size") }</th><th></th></tr>
                { for models.iter().map(|m| {
                    let size: u64 = m.files.iter().map(|f| f.bytes).sum();
                    let folder = m.files.first().map(|f| format!("{}/{}", current.models_root.trim_end_matches(['/', '\\']), f.path.rsplit_once('/').map(|(d, _)| d).unwrap_or(""))).unwrap_or_default();
                    html! { <tr>
                        <td><b>{ &m.name }</b><br/><span class="note">{ &m.id }</span></td>
                        <td>{ if l == Lang::Th { &m.role_th } else { &m.role_en } }</td>
                        <td class="note"><a href="#" onclick={let o = open(m.license_url.clone()); Callback::from(move |e: MouseEvent| { e.prevent_default(); o.emit(e) })}>{ &m.license }</a></td>
                        <td class="note">{ if size > 0 { format!("{:.2} GB", size as f64 / 1e9) } else { "-".into() } }</td>
                        <td>
                            if m.installed {
                                if m.mismatched.is_empty() { <span class="badge ok">{ l.t("พร้อม", "ready") }</span> } else { <span class="badge warn">{ l.t("ไฟล์ต่างรุ่น", "other version") }</span> }
                            } else if m.manual {
                                <div><span class="badge gold">{ l.t("โหลดเอง", "manual") }</span></div>
                                <button class="ghost small" onclick={open(m.page.clone())}>{ with("external", l.t("หน้าโมเดล", "Model page")) }</button>{" "}
                                { for m.files.iter().filter(|f| !f.url.is_empty()).map(|f| html! { <>
                                    <button class="ghost small" title={f.url.clone()} onclick={open(f.url.clone())}>{ with("download", f.path.rsplit('/').next().unwrap_or("").to_string()) }</button>{" "}
                                </> }) }
                                <button class="ghost small" onclick={reveal(folder.clone())}>{ with("folder", l.t("โฟลเดอร์", "Folder")) }</button>{" "}
                                <button class="ghost small" onclick={let r = reload.clone(); Callback::from(move |_| r.emit(()))}>{ with("refresh", l.t("ตรวจอีกครั้ง", "Check again")) }</button>
                            } else {
                                <button class="ghost small" onclick={install(m.id.clone())}>{ with("download", l.t("ติดตั้ง", "Install")) }</button>
                                { progress(&m.id) }
                            }
                        </td>
                    </tr> }
                }) }
            </table>
            <p class="note">{ l.t("แอปติดตั้งให้เฉพาะโมเดลที่ไลเซนส์ให้เผยแพร่ต่อได้และไม่พ่วงเงื่อนไขมาผูกแอป (MIT, Apache-2.0) ตัวที่มีป้าย โหลดเอง (OpenThai, Stable Audio, Bandit v2, Drama-3, YuE2) แอปไม่แจก: กดลิงก์ไฟล์หรือหน้าโมเดล โหลดผ่านเบราว์เซอร์ วางในโฟลเดอร์ แล้วกดตรวจอีกครั้ง อ่านไลเซนส์ของโมเดลก่อนใช้", "The app installs only models whose license lets anyone pass them on and puts no condition on the app (MIT, Apache-2.0). Models marked manual (OpenThai, Stable Audio, Bandit v2, Drama-3, YuE2) are not handed out by the app: open the file links or the model page, download in your browser, put the files in the folder and press Check again. Read each model's license first") }</p>
        </div>
    </> }
}
