// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.

//! The one job queue: one job runs at a time (one model in memory), and the next job is the oldest
//! waiting job that uses the model just used, so a batch of lines or effects loads its model once.

use crate::{Engine, hardware, jobs};
use ingodaudio_contracts::{Hardware, JobInfo, JobRequest, JobState};
use std::{
    collections::HashSet,
    sync::{Arc, Condvar, Mutex},
    time::Instant,
};

struct Entry {
    info: JobInfo,
    request: JobRequest,
}

#[derive(Default)]
struct State {
    jobs: Vec<Entry>,
    next: u64,
    cancel: HashSet<u64>,
    last_model: String,
    hardware: Option<Hardware>,
}

#[derive(Clone)]
pub struct Queue {
    state: Arc<(Mutex<State>, Condvar)>,
}

impl Queue {
    /// Start the worker. `engine` is called before each job so it sees the latest settings.
    pub fn start(engine: impl Fn() -> anyhow::Result<Engine> + Send + 'static) -> Self {
        let queue = Self { state: Arc::new((Mutex::new(State { next: 1, ..Default::default() }), Condvar::new())) };
        let worker = queue.clone();
        std::thread::Builder::new()
            .name("ingodaudio-jobs".into())
            .spawn(move || worker.work(engine))
            .expect("start the job thread");
        queue
    }

    pub fn submit(&self, request: JobRequest) -> u64 {
        let (lock, wake) = &*self.state;
        let mut state = lock.lock().expect("queue lock");
        let id = state.next;
        state.next += 1;
        let info = JobInfo { id, title: request.title(), model: request.model(), state: JobState::Queued, ..Default::default() };
        state.jobs.push(Entry { info, request });
        wake.notify_all();
        id
    }

    pub fn list(&self) -> Vec<JobInfo> {
        let (lock, _) = &*self.state;
        lock.lock().expect("queue lock").jobs.iter().rev().map(|e| e.info.clone()).collect()
    }

    pub fn get(&self, id: u64) -> Option<JobInfo> {
        self.list().into_iter().find(|j| j.id == id)
    }

    pub fn cancel(&self, id: u64) {
        let (lock, _) = &*self.state;
        let mut state = lock.lock().expect("queue lock");
        if let Some(entry) = state.jobs.iter_mut().find(|e| e.info.id == id && e.info.state == JobState::Queued) {
            entry.info.state = JobState::Cancelled;
            return;
        }
        state.cancel.insert(id);
    }

    /// Forget finished jobs.
    pub fn clear(&self) {
        let (lock, _) = &*self.state;
        lock.lock().expect("queue lock").jobs.retain(|e| matches!(e.info.state, JobState::Queued | JobState::Running));
    }

    /// The machine, measured once (refresh after a driver or card change by restarting).
    pub fn hardware(&self, engine: &Engine) -> Hardware {
        let (lock, _) = &*self.state;
        if let Some(found) = lock.lock().expect("queue lock").hardware.clone() {
            return found;
        }
        let found = hardware::detect(&engine.settings);
        lock.lock().expect("queue lock").hardware = Some(found.clone());
        found
    }

    fn set(&self, id: u64, change: impl FnOnce(&mut JobInfo)) {
        let (lock, _) = &*self.state;
        if let Some(entry) = lock.lock().expect("queue lock").jobs.iter_mut().find(|e| e.info.id == id) {
            change(&mut entry.info);
        }
    }

    fn take_next(&self) -> (u64, JobRequest) {
        let (lock, wake) = &*self.state;
        let mut state = lock.lock().expect("queue lock");
        loop {
            let waiting = |e: &&Entry| e.info.state == JobState::Queued;
            let same = state.jobs.iter().filter(waiting).find(|e| e.info.model == state.last_model).map(|e| e.info.id);
            let pick = same.or_else(|| state.jobs.iter().find(|e| e.info.state == JobState::Queued).map(|e| e.info.id));
            if let Some(id) = pick {
                let entry = state.jobs.iter_mut().find(|e| e.info.id == id).expect("picked job");
                entry.info.state = JobState::Running;
                entry.info.started = ingodaudio_library::now();
                let found = (id, entry.request.clone());
                state.last_model = entry.info.model.clone();
                return found;
            }
            state = wake.wait(state).expect("queue lock");
        }
    }

    fn work(&self, engine: impl Fn() -> anyhow::Result<Engine>) {
        loop {
            let (id, request) = self.take_next();
            let started = Instant::now();
            let result = engine().and_then(|engine| {
                let hardware = self.hardware(&engine);
                let queue = self.clone();
                let mut progress = |message: &str| queue.set(id, |info| info.message = message.to_string());
                let state = self.state.clone();
                let cancelled = move || state.0.lock().map(|s| s.cancel.contains(&id)).unwrap_or(false);
                let mut ctx = jobs::Ctx { engine: &engine, hardware: &hardware, progress: &mut progress, cancelled: &cancelled };
                jobs::run(&request, &mut ctx)
            });
            let seconds = started.elapsed().as_secs_f64();
            self.set(id, |info| {
                info.seconds = seconds;
                match result {
                    Ok(files) => {
                        info.state = JobState::Done;
                        info.outputs = files.iter().map(|f| f.display().to_string()).collect();
                        if info.message.is_empty() {
                            info.message = "เสร็จ / done".into();
                        }
                    }
                    Err(error) => {
                        info.state = if error.to_string().contains("cancelled") { JobState::Cancelled } else { JobState::Failed };
                        info.message = format!("{error:#}");
                    }
                }
            });
        }
    }
}
