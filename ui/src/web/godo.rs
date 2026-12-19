// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! GODO's round button and the chat panel that slides in from the right, as in INGODVDO.

use super::*;
use serde::Deserialize;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
struct Line {
    who: String,
    text: String,
    #[serde(default)]
    op: Option<String>,
    #[serde(default)]
    failed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
struct Chat {
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    lines: Vec<Line>,
    #[serde(default)]
    held: Vec<Value>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
struct ChatInfo {
    id: String,
    title: String,
    lines: usize,
}

#[derive(Deserialize)]
struct Turn {
    session: Chat,
}

const AUTOPILOT: &str = "godo-autopilot";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window().and_then(|w| w.local_storage().ok().flatten())
}

fn summary(step: &Value) -> (String, String) {
    let op = step["op"].as_str().unwrap_or("?").to_owned();
    let mut args = step.clone();
    if let Some(map) = args.as_object_mut() {
        map.remove("op");
    }
    let mut text = args.to_string();
    if text.chars().count() > 160 {
        text = text.chars().take(160).collect::<String>() + "…";
    }
    (op, text)
}

/// The brain line under GODO's header: what it thinks with, and a warning when ChatGPT is not connected.
fn brain_line(lang: Lang, settings: &Settings, account: Option<&ChatgptAccount>) -> Html {
    let missing = settings.brain.provider == BrainProvider::Chatgpt && account.is_some_and(|a| !a.signed_in);
    html! {<>
        <div class="godo-brain">
            <label>{lang.t("สมอง", "Brain")}</label>
            <span class="note">{ match settings.brain.provider {
                BrainProvider::Chatgpt => format!("ChatGPT · {} · {}", settings.brain.model, settings.brain.effort.as_str()),
                BrainProvider::Local => format!("{} · {}", lang.t("ในเครื่อง", "This PC"), settings.brain.local_model),
            } }</span>
        </div>
        if missing {
            <small class="godo-brain-note error-text">{lang.t(
                "ยังไม่ได้เชื่อมบัญชี ChatGPT: ไปที่ ตั้งค่า & โมเดล → สมองของ GODO แล้วกด เชื่อมบัญชี ChatGPT",
                "No ChatGPT account connected: open Settings & Models → GODO's brain and press Connect ChatGPT account")}</small>
        }
    </>}
}

#[function_component(Godo)]
pub fn godo() -> Html {
    let shared = use_context::<Shared>().expect("shared");
    let lang = shared.lang;
    let open = use_state(|| false);
    let chat = use_state(|| None::<Chat>);
    let chats = use_state(|| None::<Vec<ChatInfo>>);
    let working = use_state(|| false);
    let error = use_state(String::new);
    let draft = use_state(String::new);
    let autopilot = use_state(|| storage().and_then(|s| s.get_item(AUTOPILOT).ok().flatten()).is_some_and(|v| v == "1"));
    let settings = use_state(|| None::<Settings>);
    let account = use_state(|| None::<ChatgptAccount>);
    let lines_ref = use_node_ref();

    // The settings (brain, standing instructions) and the account, each time the panel opens.
    {
        let (settings, account, chat, error) = (settings.clone(), account.clone(), chat.clone(), error.clone());
        use_effect_with(*open, move |&is_open| {
            if is_open {
                spawn_local(async move {
                    if let Ok(info) = invoke::<Value>("info", json!({})).await {
                        settings.set(serde_json::from_value(info["settings"].clone()).ok());
                    }
                    account.set(invoke::<ChatgptAccount>("brain_status", json!({})).await.ok());
                    if chat.is_none() {
                        match invoke::<Chat>("godo_open", json!({"id": null})).await {
                            Ok(found) => chat.set(Some(found)),
                            Err(e) => error.set(e),
                        }
                    }
                });
            }
        });
    }
    // While GODO works, read the chat again every second: each step is saved as it finishes.
    {
        let chat = chat.clone();
        let id = chat.as_ref().map(|c| c.id.clone());
        use_effect_with((*working, id), move |(busy, id)| {
            let interval = (*busy).then(|| {
                let id = id.clone();
                Interval::new(1000, move || {
                    let (chat, id) = (chat.clone(), id.clone());
                    spawn_local(async move {
                        if let Ok(found) = invoke::<Chat>("godo_open", json!({"id": id})).await
                            && found.lines.len() > chat.as_ref().map_or(0, |c| c.lines.len())
                        {
                            chat.set(Some(found));
                        }
                    });
                })
            });
            move || drop(interval)
        });
    }
    {
        let lines_ref = lines_ref.clone();
        let count = chat.as_ref().map_or(0, |c| c.lines.len());
        use_effect_with((count, *working), move |_| {
            if let Some(list) = lines_ref.cast::<web_sys::Element>() {
                list.set_scroll_top(list.scroll_height());
            }
        });
    }

    let run = {
        let (chat, working, error) = (chat.clone(), working.clone(), error.clone());
        Callback::from(move |(command, args): (&'static str, Value)| {
            let (chat, working, error) = (chat.clone(), working.clone(), error.clone());
            working.set(true);
            error.set(String::new());
            spawn_local(async move {
                match invoke::<Turn>(command, args).await {
                    Ok(turn) => chat.set(Some(turn.session)),
                    Err(e) => error.set(e),
                }
                working.set(false);
            });
        })
    };
    let send = {
        let (draft, chat, working, autopilot, run) = (draft.clone(), chat.clone(), working.clone(), autopilot.clone(), run.clone());
        Callback::from(move |()| {
            let text = draft.trim().to_owned();
            let Some(id) = chat.as_ref().map(|c| c.id.clone()) else { return };
            if text.is_empty() || *working {
                return;
            }
            draft.set(String::new());
            // Show the message at once; the turn's answer replaces the chat.
            if let Some(mut shown) = (*chat).clone() {
                shown.lines.push(Line { who: "person".into(), text: text.clone(), ..Default::default() });
                chat.set(Some(shown));
            }
            run.emit(("godo_say", json!({"id": id, "message": text, "autopilot": *autopilot})));
        })
    };
    let answer = |approve: bool| {
        let (chat, autopilot, run) = (chat.clone(), autopilot.clone(), run.clone());
        Callback::from(move |_: MouseEvent| {
            if let Some(id) = chat.as_ref().map(|c| c.id.clone()) {
                run.emit(("godo_answer", json!({"id": id, "approve": approve, "autopilot": *autopilot})));
            }
        })
    };
    let stop = Callback::from(|_: MouseEvent| {
        spawn_local(async {
            let _ = invoke::<()>("godo_stop", json!({})).await;
        })
    });
    let fresh = {
        let (chat, chats, error) = (chat.clone(), chats.clone(), error.clone());
        Callback::from(move |_: MouseEvent| {
            let (chat, error) = (chat.clone(), error.clone());
            chats.set(None);
            spawn_local(async move {
                match invoke::<Chat>("godo_new", json!({})).await {
                    Ok(found) => chat.set(Some(found)),
                    Err(e) => error.set(e),
                }
            });
        })
    };
    let history = {
        let (chats, error) = (chats.clone(), error.clone());
        Callback::from(move |_: MouseEvent| {
            if chats.is_some() {
                chats.set(None);
                return;
            }
            let (chats, error) = (chats.clone(), error.clone());
            spawn_local(async move {
                match invoke::<Vec<ChatInfo>>("godo_chats", json!({})).await {
                    Ok(list) => chats.set(Some(list)),
                    Err(e) => error.set(e),
                }
            });
        })
    };
    let pick_chat = |id: String| {
        let (chat, chats, error) = (chat.clone(), chats.clone(), error.clone());
        Callback::from(move |_: MouseEvent| {
            let (chat, error, id) = (chat.clone(), error.clone(), id.clone());
            chats.set(None);
            spawn_local(async move {
                match invoke::<Chat>("godo_open", json!({"id": id})).await {
                    Ok(found) => chat.set(Some(found)),
                    Err(e) => error.set(e),
                }
            });
        })
    };
    let delete_chat = |id: String| {
        let (chat, chats, error) = (chat.clone(), chats.clone(), error.clone());
        Callback::from(move |event: MouseEvent| {
            event.stop_propagation();
            let confirmed = web_sys::window()
                .and_then(|w| w.confirm_with_message(lang.t("ลบแชตนี้?", "Delete this chat?")).ok())
                .unwrap_or(false);
            if !confirmed {
                return;
            }
            let (chat, chats, error, id) = (chat.clone(), chats.clone(), error.clone(), id.clone());
            spawn_local(async move {
                if let Err(e) = invoke::<()>("godo_delete", json!({"id": id})).await {
                    return error.set(e);
                }
                if chat.as_ref().is_some_and(|c| c.id == id)
                    && let Ok(found) = invoke::<Chat>("godo_new", json!({})).await
                {
                    chat.set(Some(found));
                }
                if let Ok(list) = invoke::<Vec<ChatInfo>>("godo_chats", json!({})).await {
                    chats.set(Some(list));
                }
            });
        })
    };
    let toggle_open = {
        let open = open.clone();
        Callback::from(move |_: MouseEvent| open.set(!*open))
    };
    let toggle_autopilot = {
        let autopilot = autopilot.clone();
        Callback::from(move |event: Event| {
            let on = checked(&event);
            if let Some(store) = storage() {
                let _ = store.set_item(AUTOPILOT, if on { "1" } else { "0" });
            }
            autopilot.set(on);
        })
    };
    let on_input = {
        let draft = draft.clone();
        Callback::from(move |event: InputEvent| draft.set(area_value(&event)))
    };
    let on_key = {
        let send = send.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.key() == "Enter" && !event.shift_key() && !event.is_composing() {
                event.prevent_default();
                send.emit(());
            }
        })
    };
    let on_submit = {
        let send = send.clone();
        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();
            send.emit(());
        })
    };
    let example = |text: &'static str| {
        let draft = draft.clone();
        Callback::from(move |_: MouseEvent| draft.set(text.to_owned()))
    };

    // The person's standing instructions for GODO, kept in Settings.
    let setup = use_state(|| None::<String>);
    let toggle_setup = {
        let (setup, settings) = (setup.clone(), settings.clone());
        Callback::from(move |_: MouseEvent| {
            if setup.is_some() {
                setup.set(None);
            } else {
                setup.set(Some(settings.as_ref().map(|s| s.godo_instructions.clone()).unwrap_or_default()));
            }
        })
    };
    let setup_input = {
        let setup = setup.clone();
        Callback::from(move |event: InputEvent| setup.set(Some(area_value(&event))))
    };
    let save_setup = {
        let (setup, settings, error) = (setup.clone(), settings.clone(), error.clone());
        Callback::from(move |_: MouseEvent| {
            let Some(mut value) = (*settings).clone() else { return };
            value.godo_instructions = (*setup).clone().unwrap_or_default().trim().to_owned();
            let (setup, settings, error) = (setup.clone(), settings.clone(), error.clone());
            spawn_local(async move {
                match invoke::<()>("save_settings", json!({"settings": value})).await {
                    Ok(()) => {
                        settings.set(Some(value));
                        setup.set(None);
                    }
                    Err(e) => error.set(e),
                }
            });
        })
    };

    let lines = chat.as_ref().map(|c| c.lines.clone()).unwrap_or_default();
    let held = chat.as_ref().map(|c| c.held.clone()).unwrap_or_default();
    let title = chat
        .as_ref()
        .map(|c| c.title.clone())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| lang.t("แชตใหม่", "New chat").to_owned());
    let examples = [
        lang.t(
            "สร้างตัวละคร ลุงแก่ เสียงชายไทยวัย 60 เสียงแหบ ใจดี แล้วให้พูดว่า สวัสดีหลานๆ วันนี้ฝนตกนะ",
            "Add a character Old Uncle, a kind husky Thai man of 60, and have him say: hello kids, it is raining today",
        ),
        lang.t("ถอดเสียงไฟล์นี้เป็นซับไทย: ", "Transcribe this file into subtitles: "),
        lang.t("ทำเสียงเอฟเฟกต์ประตูไม้ปิดดังปัง 3 วินาที ให้เลือก 3 แบบ", "Make a 3-second wooden door slam, three takes to choose from"),
    ];

    html! {<>
        if !*open {
            <button type="button" class="godo-fab" onclick={toggle_open.clone()} title={lang.t("คุยกับ GODO", "Talk to GODO")} aria-label="GODO">
                <img src="godo.png" alt=""/>
            </button>
        }
        <aside class={classes!("godo-panel", open.then_some("open"))} aria-hidden={(!*open).to_string()} aria-label="GODO">
            <header class="godo-head">
                <img class="godo-avatar" src="godo.png" alt=""/>
                <div class="godo-who">
                    <span class="godo-name"><span class="pet">{"โกโด"}</span><span class="tag">{"GODO"}</span></span>
                    <small title={title.clone()}>{title}</small>
                </div>
                <button type="button" class={classes!("godo-icon", setup.is_some().then_some("is-on"))} onclick={toggle_setup}
                    title={lang.t("คำสั่งประจำของ GODO", "GODO's standing instructions")}>{ic("settings")}</button>
                <button type="button" class="godo-icon" onclick={history} title={lang.t("แชตก่อนหน้า", "Earlier chats")}>{ic("queue")}</button>
                <button type="button" class="godo-icon" onclick={fresh} title={lang.t("แชตใหม่", "New chat")}>{ic("plus")}</button>
                <button type="button" class="godo-icon" onclick={toggle_open} title={lang.t("ปิด", "Close")}>{ic("close")}</button>
            </header>
            if let Some(value) = settings.as_ref() {
                {brain_line(lang, value, account.as_ref())}
            }
            if let Some(text) = setup.as_ref() {
                <div class="godo-setup">
                    <label for="godo-setup-text">{lang.t("คำสั่งประจำ: GODO ทำตามทุกแชต", "Standing instructions: GODO follows them in every chat")}</label>
                    <textarea id="godo-setup-text" rows="5" maxlength="4000" value={text.clone()} oninput={setup_input}
                        placeholder={lang.t("เช่น บทพูดไทยใช้ Drama-3 เสมอ · ซับไทยบรรทัดละไม่เกิน 30 ตัว · ถามก่อนทำเพลงยาวเกิน 2 นาที",
                            "e.g. Always speak Thai lines with Drama-3 · Thai subtitles at most 30 characters a line · ask before songs longer than 2 minutes")}/>
                    <small class="note">{lang.t("GODO ตอบเป็นภาษาเดียวกับที่คุณพิมพ์ถามเสมอ", "GODO always answers in the language you write in")}</small>
                    <div class="godo-setup-actions">
                        <button type="button" class="ghost small" onclick={let setup = setup.clone(); move |_| setup.set(None)}>{lang.t("ยกเลิก", "Cancel")}</button>
                        <button type="button" class="primary small" onclick={save_setup}>{lang.t("บันทึก", "Save")}</button>
                    </div>
                </div>
            }
            if let Some(list) = chats.as_ref() {
                <div class="godo-history">
                    if list.is_empty() {
                        <p class="note">{lang.t("ยังไม่มีแชต", "No chats yet")}</p>
                    }
                    {for list.iter().map(|item| html! {
                        <div class="godo-chat-row" role="button" tabindex="0" onclick={pick_chat(item.id.clone())}>
                            <span>{if item.title.is_empty() { lang.t("แชตใหม่", "New chat").to_owned() } else { item.title.clone() }}</span>
                            <small>{format!("{} {}", item.lines, lang.t("บรรทัด", "lines"))}</small>
                            <button type="button" class="godo-icon" onclick={delete_chat(item.id.clone())} title={lang.t("ลบแชต", "Delete chat")}>{ic("trash")}</button>
                        </div>
                    })}
                </div>
            }
            <div class="godo-lines" ref={lines_ref}>
                if lines.is_empty() {
                    <div class="godo-welcome">
                        <img src="godo.png" alt=""/>
                        <span class="godo-name big"><span class="pet">{"โกโด"}</span><span class="tag">{"GODO"}</span></span>
                        <p>{lang.t(
                            "สวัสดีครับ ผมโกโด สั่งงานเป็นภาษาคนได้เลย ผมถอดเสียงทำซับ สร้างตัวละครกับเสียง ให้ตัวละครพูด ทำเพลง BGM เสียงเอฟเฟกต์ และแยกเสียงให้ได้ งานที่โหลดโมเดลหรือหยุดงาน ผมจะถามก่อนเสมอ",
                            "Hi, I'm GODO. Tell me what you want in plain words. I can transcribe and subtitle, make characters and voices, have them speak, make songs, BGM and effects, and split sound. I always ask before loading a model or stopping a job.")}</p>
                        {for examples.into_iter().map(|text| html! {
                            <button type="button" class="godo-example" onclick={example(text)}>{text}</button>
                        })}
                    </div>
                }
                {for lines.iter().map(|line| match line.who.as_str() {
                    "person" => html! {<div class="godo-msg me">{&line.text}</div>},
                    "godo" => html! {<div class="godo-msg bot">{&line.text}</div>},
                    _ => html! {
                        <details class={classes!("godo-step", line.failed.then_some("failed"))}>
                            <summary>
                                <span class="godo-mark" aria-label={if line.failed { "failed" } else { "done" }}></span>
                                <code>{line.op.clone().unwrap_or_default()}</code>
                            </summary>
                            <pre>{&line.text}</pre>
                        </details>
                    },
                })}
                if *working {
                    <div class="godo-working">
                        <span class="godo-dots" aria-hidden="true"><i/><i/><i/></span>
                        <span>{lang.t("โกโดกำลังทำงาน…", "GODO is working…")}</span>
                        <button type="button" class="godo-stop" onclick={stop}>{lang.t("หยุด", "Stop")}</button>
                    </div>
                }
            </div>
            if !held.is_empty() && !*working {
                <div class="godo-approval">
                    <p><strong>{lang.t("โกโดขออนุญาตก่อนทำขั้นตอนนี้", "GODO asks before these steps")}</strong></p>
                    <ul>
                        {for held.iter().map(|step| {
                            let (op, args) = summary(step);
                            html! {<li><code>{op}</code><span>{args}</span></li>}
                        })}
                    </ul>
                    <div class="godo-row">
                        <button type="button" class="primary" onclick={answer(true)}>{lang.t("อนุญาต", "Allow")}</button>
                        <button type="button" class="ghost" onclick={answer(false)}>{lang.t("ไม่อนุญาต", "Decline")}</button>
                    </div>
                </div>
            }
            if !error.is_empty() {
                <p class="godo-error" role="alert">{&*error}</p>
            }
            <form class="godo-input" onsubmit={on_submit}>
                <textarea rows="3" value={(*draft).clone()} oninput={on_input} onkeydown={on_key}
                    placeholder={lang.t("พิมพ์สั่งโกโด… (Enter ส่ง, Shift+Enter ขึ้นบรรทัด)", "Tell GODO… (Enter to send, Shift+Enter for a new line)")}/>
                <div class="godo-row">
                    <label class="godo-auto" title={lang.t("เปิดแล้วโกโดจะรันงานที่ใช้โมเดลโดยไม่ถามก่อน", "When on, GODO runs model work without asking first")}>
                        <input type="checkbox" checked={*autopilot} onchange={toggle_autopilot}/>
                        <span>{lang.t("ทำต่อเองไม่ต้องถาม", "Autopilot")}</span>
                    </label>
                    <button type="submit" class="primary" disabled={*working || draft.trim().is_empty() || chat.is_none()}>
                        {lang.t("ส่ง", "Send")}
                    </button>
                </div>
            </form>
        </aside>
    </>}
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
struct Login {
    code: Option<DeviceCode>,
    running: bool,
    #[serde(default)]
    error: String,
}

#[derive(Properties, PartialEq)]
pub struct BrainProps {
    pub settings: Settings,
    pub change: Callback<BrainSettings>,
    pub save: Callback<MouseEvent>,
    pub saved: bool,
}

/// Settings → GODO's brain: connect the ChatGPT account, pick the model and effort, or a model on this PC.
#[function_component(BrainCard)]
pub fn brain_card(props: &BrainProps) -> Html {
    let shared = use_context::<Shared>().expect("shared");
    let l = shared.lang;
    let account = use_state(|| None::<ChatgptAccount>);
    let models = use_state(Vec::<AccountModel>::new);
    let login = use_state(Login::default);
    let refresh = {
        let (account, models) = (account.clone(), models.clone());
        Callback::from(move |()| {
            let (account, models) = (account.clone(), models.clone());
            spawn_local(async move {
                let found = invoke::<ChatgptAccount>("brain_status", json!({})).await.ok();
                if found.as_ref().is_some_and(|a| a.signed_in)
                    && let Ok(list) = invoke::<Vec<AccountModel>>("brain_models", json!({})).await
                {
                    models.set(list);
                }
                account.set(found);
            });
        })
    };
    {
        let refresh = refresh.clone();
        use_effect_with((), move |_| refresh.emit(()));
    }
    // While a sign-in runs, show its code and notice when it ends.
    {
        let (login, refresh) = (login.clone(), refresh.clone());
        use_effect_with(login.running, move |&running| {
            let interval = running.then(|| {
                Interval::new(1000, move || {
                    let (login, refresh) = (login.clone(), refresh.clone());
                    spawn_local(async move {
                        if let Ok(state) = invoke::<Login>("brain_login_state", json!({})).await {
                            if !state.running {
                                refresh.emit(());
                            }
                            login.set(state);
                        }
                    });
                })
            });
            move || drop(interval)
        });
    }
    let connect = {
        let (login, error) = (login.clone(), shared.error.clone());
        Callback::from(move |_: MouseEvent| {
            let (login, error) = (login.clone(), error.clone());
            spawn_local(async move {
                match invoke::<()>("brain_login", json!({})).await {
                    Ok(()) => login.set(Login { running: true, ..Default::default() }),
                    Err(e) => error.emit(e),
                }
            });
        })
    };
    let cancel = Callback::from(|_: MouseEvent| spawn_local(async { let _ = invoke::<()>("brain_login_cancel", json!({})).await; }));
    let disconnect = {
        let (refresh, models) = (refresh.clone(), models.clone());
        Callback::from(move |_: MouseEvent| {
            let confirmed = web_sys::window()
                .and_then(|w| w.confirm_with_message(l.t("เลิกเชื่อมบัญชี ChatGPT?", "Disconnect the ChatGPT account?")).ok())
                .unwrap_or(false);
            if !confirmed {
                return;
            }
            let (refresh, models) = (refresh.clone(), models.clone());
            spawn_local(async move {
                let _ = invoke::<()>("brain_logout", json!({})).await;
                models.set(Vec::new());
                refresh.emit(());
            });
        })
    };
    let brain = props.settings.brain.clone();
    let set = |change: fn(&mut BrainSettings, String)| {
        let (brain, callback) = (brain.clone(), props.change.clone());
        Callback::from(move |value: String| {
            let mut next = brain.clone();
            change(&mut next, value);
            callback.emit(next);
        })
    };
    let pick_model = {
        let (brain, callback, models) = (brain.clone(), props.change.clone(), models.clone());
        Callback::from(move |event: Event| {
            let id = select_value(&event);
            let mut next = brain.clone();
            // Keep the effort when the new model has it, else the model's own default.
            if let Some(model) = models.iter().find(|m| m.id == id)
                && !model.efforts.contains(&next.effort)
            {
                next.effort = model.default_effort;
            }
            next.model = id;
            callback.emit(next);
        })
    };
    let efforts: Vec<Effort> = models
        .iter()
        .find(|m| m.id == brain.model)
        .map(|m| m.efforts.clone())
        .filter(|e| !e.is_empty())
        .unwrap_or_else(|| Effort::ALL.to_vec());
    let listed = models.iter().any(|m| m.id == brain.model);
    let signed_in = account.as_ref().is_some_and(|a| a.signed_in);
    html! {
        <div class="card"><h2>{ l.t("สมองของ GODO", "GODO's brain") }</h2>
            <p class="note">{ l.t(
                "GODO คือผู้ช่วยในแอป (ปุ่มกลมมุมขวาล่าง) มันคิดด้วยโมเดลในบัญชี ChatGPT ของคุณเอง (ค่าเริ่มต้น GPT-6-Luna คิดระดับ high) หรือโมเดลในเครื่องนี้ที่เปิดแบบ OpenAI-compatible",
                "GODO is the in-app agent (the round button, bottom right). It thinks with a model of your own ChatGPT account (GPT-6-Luna, high effort, by default) or a model on this PC behind an OpenAI-compatible endpoint") }</p>
            <div class="row"><label>{ l.t("ใช้", "Use") }</label>
                <select onchange={let e = set(|b, v| b.provider = if v == "local" { BrainProvider::Local } else { BrainProvider::Chatgpt }); Callback::from(move |ev: Event| e.emit(select_value(&ev)))}>
                    <option value="chatgpt" selected={brain.provider == BrainProvider::Chatgpt}>{ l.t("บัญชี ChatGPT", "ChatGPT account") }</option>
                    <option value="local" selected={brain.provider == BrainProvider::Local}>{ l.t("โมเดลในเครื่องนี้", "A model on this PC") }</option>
                </select>
            </div>
            if brain.provider == BrainProvider::Chatgpt {
                <div class="row"><label>{"ChatGPT"}</label>
                    { match account.as_ref() {
                        Some(a) if a.signed_in => html! {<>
                            <span class="badge ok">{ l.t("เชื่อมแล้ว", "connected") }</span>
                            <span class="note">{ format!("{} · {}", a.email, a.plan) }</span>
                            <button class="ghost small" onclick={disconnect}>{ l.t("เลิกเชื่อม", "Disconnect") }</button>
                        </>},
                        _ if login.running => html! {},
                        _ => html! { <button class="primary" onclick={connect}>{ with("external", l.t("เชื่อมบัญชี ChatGPT", "Connect ChatGPT account")) }</button> },
                    } }
                </div>
                if login.running {
                    <div class="row">
                        if let Some(code) = login.code.as_ref() {
                            <div>
                                <div class="note">{ l.t("เบราว์เซอร์เปิดหน้านี้ให้แล้ว ล็อกอิน ChatGPT แล้วใส่รหัส:", "Your browser opened this page: sign in to ChatGPT and enter the code:") }</div>
                                <div class="path">{ &code.url }</div>
                                <div class="brain-code">{ &code.code }</div>
                            </div>
                        } else {
                            <span class="note">{"…"}</span>
                        }
                        <button class="ghost small" onclick={cancel}>{ l.t("ยกเลิก", "Cancel") }</button>
                    </div>
                }
                if !login.error.is_empty() {
                    <div class="error">{ &login.error }</div>
                }
                <div class="row"><label>{ l.t("โมเดล", "Model") }</label>
                    if signed_in && !models.is_empty() {
                        <select onchange={pick_model}>
                            { for models.iter().map(|m| html! { <option value={m.id.clone()} selected={m.id == brain.model}>{ format!("{} ({})", m.title, m.id) }</option> }) }
                            if !listed { <option value={brain.model.clone()} selected=true>{ &brain.model }</option> }
                        </select>
                    } else {
                        <input type="text" value={brain.model.clone()} oninput={let e = set(|b, v| b.model = v.trim().to_owned()); Callback::from(move |ev: InputEvent| e.emit(text_value(&ev)))} />
                    }
                    <label style="min-width:auto">{ l.t("ระดับการคิด", "Effort") }</label>
                    <select onchange={let e = set(|b, v| if let Some(x) = Effort::parse(&v) { b.effort = x }); Callback::from(move |ev: Event| e.emit(select_value(&ev)))}>
                        { for efforts.iter().map(|e| html! { <option value={e.as_str()} selected={*e == brain.effort}>{ e.as_str() }</option> }) }
                    </select>
                </div>
                <p class="note">{ l.t(
                    "เชื่อมแบบเดียวกับ INGODVDO: ล็อกอินผ่านหน้า OpenAI ด้วยรหัสครั้งเดียว แอปเก็บสิทธิ์ไว้ในโฟลเดอร์ของแอปเอง ไม่เก็บรหัสผ่าน และไม่ต้องลง Codex CLI ใช้โควตาแพ็กเกจ ChatGPT ของคุณ",
                    "Connected the INGODVDO way: sign in on OpenAI's page with a one-time code. The app keeps the sign-in in its own folder, never your password, and needs no Codex CLI. It uses your ChatGPT plan's allowance") }</p>
            } else {
                <div class="row"><label>{"URL"}</label>
                    <input type="text" value={brain.local_url.clone()} oninput={let e = set(|b, v| b.local_url = v); Callback::from(move |ev: InputEvent| e.emit(text_value(&ev)))} /></div>
                <div class="row"><label>{ l.t("โมเดล", "Model") }</label>
                    <input type="text" value={brain.local_model.clone()} oninput={let e = set(|b, v| b.local_model = v); Callback::from(move |ev: InputEvent| e.emit(text_value(&ev)))} /></div>
                <p class="note">{ l.t("เช่น llama-swap, LM Studio หรือ llama.cpp server บนเครื่องนี้ (127.0.0.1) ไม่มีอะไรออกนอกเครื่อง", "e.g. llama-swap, LM Studio or a llama.cpp server on this PC (127.0.0.1). Nothing leaves the PC") }</p>
            }
            <div class="row"><button class="primary" onclick={props.save.clone()}>{ with("check", l.t("บันทึก", "Save")) }</button>
                if props.saved { <span class="badge ok">{ l.t("บันทึกแล้ว", "saved") }</span> }</div>
        </div>
    }
}
