// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
use super::*;
use anyhow::bail;
use serde_json::json;
use std::cell::RefCell;

struct Script(RefCell<Vec<&'static str>>, RefCell<Vec<String>>);

impl Script {
    fn new(answers: &[&'static str]) -> Self {
        Self(RefCell::new(answers.iter().rev().copied().collect()), RefCell::default())
    }
}

impl Brain for Script {
    fn think(&self, _instructions: &str, request: &str) -> Result<String> {
        self.1.borrow_mut().push(request.to_owned());
        match self.0.borrow_mut().pop() {
            Some(text) => Ok(text.to_owned()),
            None => bail!("script ran out"),
        }
    }
}

#[derive(Default)]
struct Desk(RefCell<Vec<Value>>);

impl Hands for Desk {
    fn act(&self, step: &Step) -> Result<Value> {
        self.0.borrow_mut().push(step.request());
        match step.op.as_str() {
            "character_add" => Ok(json!({"id": "c007", "name": "Rain"})),
            "speak" => Ok(json!({"job": 41})),
            "library" => bail!("library folder missing"),
            _ => Ok(json!({"ok": true})),
        }
    }
    fn situation(&self) -> String {
        "Characters: none".into()
    }
}

#[test]
fn reads_json_inside_prose_and_fences() {
    let text = "Sure!\n```json\n{\"message\":\"สวัสดี {ครับ}\",\"actions\":[{\"op\":\"library\"}],\"done\":false}\n```";
    let answer = reply::parse(text).unwrap();
    assert_eq!(answer.message, "สวัสดี {ครับ}");
    assert_eq!(answer.actions[0].op, "library");
}

#[test]
fn accepts_nested_args_and_aliases() {
    let answer = reply::parse(r#"{"say":"ok","calls":[{"tool":"wait_job","args":{"job":3}}]}"#).unwrap();
    assert_eq!(answer.actions[0].request(), json!({"op":"wait_job","job":3}));
}

#[test]
fn plain_answer_ends_the_turn() {
    let brain = Script::new(&[r#"{"message":"Hello","actions":[]}"#]);
    let desk = Desk::default();
    let mut s = Session::new("a");
    assert_eq!(talk(&brain, &desk, &mut s, "hi", false), Outcome::Replied);
    assert_eq!(s.title, "hi");
    assert_eq!(s.lines.last().unwrap().text, "Hello");
    assert!(desk.0.borrow().is_empty());
}

#[test]
fn edits_run_and_results_feed_the_next_round() {
    let brain = Script::new(&[
        r#"{"message":"Adding","actions":[{"op":"character_add","name":"Rain"}]}"#,
        r#"{"message":"c007 is ready","actions":[],"done":true}"#,
    ]);
    let desk = Desk::default();
    let mut s = Session::new("a");
    assert_eq!(talk(&brain, &desk, &mut s, "add a character", false), Outcome::Replied);
    assert_eq!(desk.0.borrow()[0], json!({"op":"character_add","name":"Rain"}));
    let second = &brain.1.borrow()[1];
    assert!(second.contains("STEP character_add ok: {\"id\":\"c007\""), "{second}");
    assert!(second.contains("Characters: none"));
}

#[test]
fn model_work_waits_for_approval_then_continues() {
    let brain = Script::new(&[
        r#"{"message":"Speak?","actions":[{"op":"speak","character":"c001","lines":["สวัสดี"]},{"op":"wait_job","job":41}]}"#,
        r#"{"message":"Done","actions":[]}"#,
    ]);
    let desk = Desk::default();
    let mut s = Session::new("a");
    let held = talk(&brain, &desk, &mut s, "say hello", false);
    assert!(matches!(held, Outcome::Approval { ref steps } if steps.len() == 2));
    assert!(desk.0.borrow().is_empty());
    assert_eq!(answer(&brain, &desk, &mut s, true, false), Outcome::Replied);
    assert_eq!(desk.0.borrow().len(), 2);
    assert!(s.held.is_empty());
}

#[test]
fn autopilot_runs_without_asking() {
    let brain = Script::new(&[
        r#"{"message":"","actions":[{"op":"sfx","prompt":"door slam","duration_s":3}]}"#,
        r#"{"message":"Queued","actions":[]}"#,
    ]);
    let desk = Desk::default();
    let mut s = Session::new("a");
    assert_eq!(talk(&brain, &desk, &mut s, "a door", true), Outcome::Replied);
    assert_eq!(desk.0.borrow().len(), 1);
}

#[test]
fn refusal_is_reported_back_to_godo() {
    let brain = Script::new(&[
        r#"{"message":"Cancel job 5?","actions":[{"op":"cancel_job","job":5}]}"#,
        r#"{"message":"Kept it running","actions":[]}"#,
    ]);
    let desk = Desk::default();
    let mut s = Session::new("a");
    talk(&brain, &desk, &mut s, "stop", false);
    answer(&brain, &desk, &mut s, false, false);
    assert!(desk.0.borrow().is_empty());
    assert!(brain.1.borrow()[1].contains("STEP cancel_job FAILED: The person said no"));
}

#[test]
fn failures_and_unknown_tools_are_visible() {
    let brain = Script::new(&[
        r#"{"message":"","actions":[{"op":"library"},{"op":"save_settings","settings":{}}]}"#,
        r#"{"message":"Sorry","actions":[]}"#,
    ]);
    let desk = Desk::default();
    let mut s = Session::new("a");
    talk(&brain, &desk, &mut s, "look", false);
    let request = &brain.1.borrow()[1];
    assert!(request.contains("STEP library FAILED: library folder missing"));
    assert!(request.contains("STEP save_settings FAILED: Unknown operation"));
    assert_eq!(desk.0.borrow().len(), 1, "settings are never reachable");
}

#[test]
fn one_retry_for_unreadable_answers() {
    let brain = Script::new(&["I think we should start.", r#"{"message":"Started","actions":[]}"#]);
    let desk = Desk::default();
    let mut s = Session::new("a");
    assert_eq!(talk(&brain, &desk, &mut s, "go", false), Outcome::Replied);
    assert!(brain.1.borrow()[1].contains("could not be read"));
}

#[test]
fn brain_errors_stop_the_turn() {
    let brain = Script::new(&[]);
    let desk = Desk::default();
    let mut s = Session::new("a");
    assert!(matches!(talk(&brain, &desk, &mut s, "go", false), Outcome::BrainTrouble { .. }));
}

#[test]
fn endless_steps_pause() {
    let many = [r#"{"message":"","actions":[{"op":"jobs"}]}"#; 20];
    let brain = Script::new(&many);
    let desk = Desk::default();
    let mut s = Session::new("a");
    assert_eq!(talk(&brain, &desk, &mut s, "loop", false), Outcome::Paused);
    assert_eq!(desk.0.borrow().len(), ROUNDS_PER_TURN);
    // On autopilot a turn runs longer before it pauses.
    let many = [r#"{"message":"","actions":[{"op":"jobs"}]}"#; 70];
    let brain = Script::new(&many);
    let desk = Desk::default();
    let mut s = Session::new("a");
    assert_eq!(talk(&brain, &desk, &mut s, "loop", true), Outcome::Paused);
    assert_eq!(desk.0.borrow().len(), super::AUTOPILOT_ROUNDS);
}

#[test]
fn long_chats_fold_into_a_recap() {
    let mut answers = vec!["Character c001, voice v1, job 4."];
    answers.push(r#"{"message":"ok","actions":[]}"#);
    let brain = Script::new(&answers);
    let desk = Desk::default();
    let mut s = Session::new("a");
    for i in 0..45 {
        s.say(Who::Person, format!("line {i}"));
    }
    talk(&brain, &desk, &mut s, "next", false);
    assert_eq!(s.recap, "Character c001, voice v1, job 4.");
    assert!(s.recap_upto > 0);
    assert!(!brain.1.borrow()[1].contains("line 0\n"));
}

#[test]
fn every_tool_has_a_unique_name_and_settings_are_absent() {
    let mut names: Vec<_> = TOOLS.iter().map(|t| t.op).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), TOOLS.len());
    for hidden in ["save_settings", "set", "install", "trash", "delete", "brain_plan"] {
        assert!(tools::find(hidden).is_none(), "{hidden}");
    }
    for job in tools::JOBS {
        assert!(tools::find(job).is_some_and(|t| t.gate == Gate::Spend), "{job}");
    }
    assert!(instructions().contains("- speak(character, lines"));
}

#[test]
fn old_results_shrink_but_this_turn_stays_whole() {
    let mut s = Session::new("a");
    s.say(Who::Person, "first");
    s.record("jobs", "x".repeat(2000), false);
    s.say(Who::Person, "second");
    s.record("jobs", "y".repeat(2000), false);
    let text = request(&s, "");
    assert!(!text.contains(&"x".repeat(700)));
    assert!(text.contains(&"y".repeat(2000)));
}

struct Stopper;
impl Hands for Stopper {
    fn act(&self, _step: &Step) -> Result<Value> {
        unreachable!()
    }
    fn stop_requested(&self) -> bool {
        true
    }
}

#[test]
fn stop_wins_before_the_brain_is_asked() {
    let brain = Script::new(&[]);
    let mut s = Session::new("a");
    assert_eq!(talk(&brain, &Stopper, &mut s, "go", false), Outcome::Stopped);
    assert!(brain.1.borrow().is_empty());
}

#[test]
fn model_work_and_cancelling_ask_first_reading_does_not() {
    let none = serde_json::Map::new();
    for op in ["transcribe", "music", "sfx", "separate", "clone_voice", "cancel_job"] {
        assert!(tools::gate_of(op, &none).is_some_and(Gate::needs_approval), "{op}");
    }
    for op in ["library", "jobs", "wait_job", "read_text", "character_add", "set_master"] {
        assert!(!tools::gate_of(op, &none).is_some_and(Gate::needs_approval), "{op}");
    }
    assert_eq!(tools::gate_of("unknown_op", &none), None);
}

#[test]
fn wrapped_fields_and_tool_call_strings_are_read() {
    let answer = reply::parse(
        r#"{"message":"m","actions":[{"op":"music","argument":{"prompt":"lofi","bgm":true}},{"name":"wait_job","arguments":"{\"job\":4}"}]}"#,
    )
    .unwrap();
    assert_eq!(answer.actions[0].request(), json!({"op":"music","prompt":"lofi","bgm":true}));
    assert_eq!(answer.actions[1].request(), json!({"op":"wait_job","job":4}));
}

#[test]
fn the_same_failing_step_is_not_repeated_forever() {
    let bad = r#"{"message":"again","actions":[{"op":"library"}]}"#;
    let brain = Script::new(&[bad, bad, bad, bad, bad]);
    let desk = Desk::default();
    let mut s = Session::new("a");
    assert_eq!(talk(&brain, &desk, &mut s, "make it", true), Outcome::Replied);
    assert_eq!(desk.0.borrow().len(), 1, "the failing step ran once");
    assert!(s.lines.last().unwrap().text.contains("stuck"));
}

#[test]
fn autopilot_pushes_a_plan_without_steps() {
    let brain = Script::new(&[
        r#"{"message":"I will make the effect","actions":[]}"#,
        r#"{"message":"","actions":[{"op":"sfx","prompt":"rain","duration_s":5}]}"#,
        r#"{"message":"Queued","actions":[]}"#,
    ]);
    let desk = Desk::default();
    let mut s = Session::new("a");
    assert_eq!(talk(&brain, &desk, &mut s, "rain", true), Outcome::Replied);
    let ran: Vec<String> = desk.0.borrow().iter().map(|r| r["op"].as_str().unwrap_or("").to_owned()).collect();
    assert_eq!(ran, vec!["sfx"]);
}

struct Listener(RefCell<String>);

impl Brain for Listener {
    fn think(&self, instructions: &str, _request: &str) -> Result<String> {
        *self.0.borrow_mut() = instructions.to_owned();
        Ok(r#"{"message":"ok","actions":[],"done":true}"#.to_owned())
    }
}

struct Guided;

impl Hands for Guided {
    fn act(&self, _step: &Step) -> Result<Value> {
        unreachable!()
    }
    fn guidance(&self) -> String {
        "  Always speak Thai lines with Drama-3.  ".to_owned()
    }
}

#[test]
fn the_persons_standing_instructions_reach_godo_and_the_reply_follows_their_language() -> Result<()> {
    let brain = Listener(RefCell::default());
    ask(&brain, &Guided, &Session::new("a"), None)?;
    let heard = brain.0.borrow();
    assert!(heard.ends_with("standing instructions (follow them unless they break a rule above; the reply language rule always holds):\nAlways speak Thai lines with Drama-3."));
    assert!(heard.contains("in the language of the person's latest message"));
    let brain = Listener(RefCell::default());
    ask(&brain, &Desk::default(), &Session::new("a"), None)?;
    assert!(!brain.0.borrow().contains("standing instructions"));
    Ok(())
}
