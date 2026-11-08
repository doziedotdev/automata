//! Runs macros.
//!
//! One run at a time, on its own thread. Every wait is a deadline on a pausable virtual
//! clock, stop takes effect within ~10 ms, and anything the macro is holding down (keys,
//! mouse buttons) is released however the run ends, so a stopped drag never leaves a
//! button stuck.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::chain;
use crate::input::CharKeys;
use crate::keys::{self, Key};
use crate::model::{Action, Curve, Macro, MouseButton, Point, Sample, Step};
use crate::motion;
use crate::timing::{Cancelled, Clock, Controls, HighResTimer};

/// The macros a run may call, by id, resolved and checked before the run starts.
pub type Library = HashMap<String, Macro>;

/// Where synthetic input goes. The real one is `SystemInput`; tests use a recorder.
pub trait Sink: Send + Sync {
    fn cursor_pos(&self) -> Point;
    fn move_to(&self, p: Point);
    fn move_by(&self, dx: i32, dy: i32);
    fn button(&self, b: MouseButton, down: bool);
    fn wheel(&self, dx: i32, dy: i32);
    fn key(&self, k: Key, down: bool);
    fn char_keys(&self, ch: char) -> Option<CharKeys>;
    fn unicode(&self, ch: char);
}

pub struct SystemInput;

impl Sink for SystemInput {
    fn cursor_pos(&self) -> Point {
        crate::input::cursor_pos()
    }
    fn move_to(&self, p: Point) {
        crate::input::move_to(p)
    }
    fn move_by(&self, dx: i32, dy: i32) {
        crate::input::move_by(dx, dy)
    }
    fn button(&self, b: MouseButton, down: bool) {
        crate::input::button(b, down)
    }
    fn wheel(&self, dx: i32, dy: i32) {
        crate::input::wheel(dx, dy)
    }
    fn key(&self, k: Key, down: bool) {
        crate::input::key(k, down)
    }
    fn char_keys(&self, ch: char) -> Option<CharKeys> {
        crate::input::char_keys(ch)
    }
    fn unicode(&self, ch: char) {
        crate::input::unicode(ch)
    }
}

/// Protects Automata from automating itself (clicking its own Run button forever, or
/// typing a macro's text into its own editor).
pub struct Guard {
    pub point_is_self: Box<dyn Fn(Point) -> bool + Send + Sync>,
    pub focus_is_self: Box<dyn Fn() -> bool + Send + Sync>,
    /// Checked once when the run proper starts (after the countdown), for problems the
    /// user should see, such as a target app Windows will not let us control.
    pub target_warning: Box<dyn Fn() -> Option<String> + Send + Sync>,
}

impl Guard {
    #[cfg(test)]
    pub fn none() -> Self {
        Guard { point_is_self: Box::new(|_| false), focus_is_self: Box::new(|| false), target_warning: Box::new(|| None) }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    #[default]
    Countdown,
    Running,
    Paused,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoopFrame {
    pub id: String,
    pub iteration: u32,
    /// 0 means forever.
    pub times: u32,
}

/// A Run macro step in progress: `id` is that step in its caller, outermost call first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CallFrame {
    pub id: String,
    pub macro_id: String,
    pub macro_name: String,
    pub cycle: u32,
    /// 0 means forever.
    pub cycles: u32,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub macro_id: String,
    pub macro_name: String,
    pub phase: Phase,
    pub countdown_ms: u32,
    /// The innermost step running, which belongs to the deepest macro in `calls`.
    pub step_id: Option<String>,
    pub loops: Vec<LoopFrame>,
    /// Macros being run by Run macro steps, outermost first; empty in the macro itself.
    pub calls: Vec<CallFrame>,
    /// Passes of the macro that was started, not of a called one.
    pub cycle: u32,
    /// 0 means forever.
    pub cycles: u32,
    pub elapsed_ms: u64,
    pub actions: u64,
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum EndReason {
    Finished,
    Stopped,
    SelfTarget,
    Error,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunEnded {
    pub macro_id: String,
    pub reason: EndReason,
    pub message: Option<String>,
    pub elapsed_ms: u64,
    pub actions: u64,
    pub cycles: u32,
}

pub enum EngineEvent {
    Started(Progress),
    Progress(Progress),
    Ended(RunEnded),
}

pub type Emit = Arc<dyn Fn(EngineEvent) + Send + Sync>;

struct Current {
    controls: Arc<Controls>,
    macro_id: String,
}

pub struct Engine {
    sink: Arc<dyn Sink>,
    guard: Arc<Guard>,
    emit: Emit,
    current: Arc<Mutex<Option<Current>>>,
}

impl Engine {
    pub fn new(sink: Arc<dyn Sink>, guard: Guard, emit: Emit) -> Self {
        Engine { sink, guard: Arc::new(guard), emit, current: Arc::new(Mutex::new(None)) }
    }

    pub fn running_macro(&self) -> Option<String> {
        self.current.lock().unwrap().as_ref().map(|c| c.macro_id.clone())
    }

    pub fn stop(&self) {
        if let Some(c) = self.current.lock().unwrap().as_ref() {
            c.controls.cancel.store(true, Ordering::Relaxed);
        }
    }

    /// Returns whether the run is now paused.
    pub fn toggle_pause(&self) -> Option<bool> {
        let guard = self.current.lock().unwrap();
        let c = guard.as_ref()?;
        let paused = !c.controls.paused.load(Ordering::Relaxed);
        c.controls.paused.store(paused, Ordering::Relaxed);
        Some(paused)
    }

    /// Run `m`. `library` holds every macro it calls (see `chain::resolve`); a Run macro
    /// step whose macro is not in it ends the run with an error.
    pub fn start(&self, m: Macro, library: Library, countdown_ms: u32) -> Result<(), String> {
        let controls = Arc::new(Controls::default());
        {
            let mut cur = self.current.lock().unwrap();
            if cur.is_some() {
                return Err("A macro is already running".into());
            }
            *cur = Some(Current { controls: controls.clone(), macro_id: m.id.clone() });
        }

        let progress = Arc::new(Mutex::new(Progress {
            macro_id: m.id.clone(),
            macro_name: m.name.clone(),
            phase: if countdown_ms > 0 { Phase::Countdown } else { Phase::Running },
            countdown_ms,
            cycles: m.repeat,
            ..Default::default()
        }));
        (self.emit)(EngineEvent::Started(progress.lock().unwrap().clone()));

        let done = Arc::new(AtomicBool::new(false));
        let paused_ms = Arc::new(AtomicU64::new(0));
        spawn_ticker(self.emit.clone(), progress.clone(), controls.clone(), done.clone(), paused_ms.clone());

        let sink = self.sink.clone();
        let guard = self.guard.clone();
        let emit = self.emit.clone();
        let current = self.current.clone();
        std::thread::Builder::new()
            .name("automata-run".into())
            .spawn(move || {
                let _hr = HighResTimer::new();
                let mut runner = Runner {
                    clock: Clock::new(controls.clone()),
                    sink,
                    guard,
                    progress: progress.clone(),
                    paused_ms,
                    offset_ms: 0,
                    speed: clamp_speed(m.speed),
                    library: Arc::new(library),
                    held_buttons: Vec::new(),
                    held_keys: Vec::new(),
                    repeat_at: None,
                    sticky: Vec::new(),
                    actions: 0,
                };
                let result = runner.run(&m, countdown_ms);
                runner.release_all();
                let elapsed_ms = runner.clock.now().as_millis() as u64;
                let cycles = progress.lock().unwrap().cycle;
                done.store(true, Ordering::Relaxed);
                *current.lock().unwrap() = None;
                let (reason, message) = match result {
                    Ok(()) => (EndReason::Finished, None),
                    Err(Halt::Cancelled) => (EndReason::Stopped, None),
                    Err(Halt::SelfTarget(msg)) => (EndReason::SelfTarget, Some(msg)),
                    Err(Halt::Invalid(msg)) => (EndReason::Error, Some(msg)),
                };
                emit(EngineEvent::Ended(RunEnded {
                    macro_id: m.id.clone(),
                    reason,
                    message,
                    elapsed_ms,
                    actions: runner.actions,
                    cycles,
                }));
            })
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

fn spawn_ticker(emit: Emit, progress: Arc<Mutex<Progress>>, controls: Arc<Controls>, done: Arc<AtomicBool>, paused_ms: Arc<AtomicU64>) {
    std::thread::spawn(move || {
        let started = Instant::now();
        while !done.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(33));
            if done.load(Ordering::Relaxed) {
                break;
            }
            let mut p = progress.lock().unwrap().clone();
            let elapsed = started.elapsed().as_millis() as u64;
            p.elapsed_ms = elapsed.saturating_sub(paused_ms.load(Ordering::Relaxed));
            if controls.paused.load(Ordering::Relaxed) {
                p.phase = Phase::Paused;
            }
            emit(EngineEvent::Progress(p));
        }
    });
}

#[derive(Debug, PartialEq)]
enum Halt {
    Cancelled,
    SelfTarget(String),
    Invalid(String),
}

impl From<Cancelled> for Halt {
    fn from(_: Cancelled) -> Self {
        Halt::Cancelled
    }
}

/// Fastest a loop with no waits may spin: one iteration per millisecond.
const MIN_LOOP_PERIOD: Duration = Duration::from_millis(1);
/// Pause between press and first motion of an authored drag, and before release.
/// Many apps ignore a drag that moves in the same instant the button goes down.
const DRAG_SETTLE_MS: u32 = 40;
/// Key repeat for held keys, like a keyboard's: a short delay, then a steady rate.
const KEY_REPEAT_DELAY: Duration = Duration::from_millis(300);
const KEY_REPEAT_EVERY: Duration = Duration::from_millis(33);

struct Runner {
    clock: Clock,
    sink: Arc<dyn Sink>,
    guard: Arc<Guard>,
    progress: Arc<Mutex<Progress>>,
    paused_ms: Arc<AtomicU64>,
    /// Wall time spent in the countdown, which "elapsed" leaves out.
    offset_ms: u64,
    /// Speed of the macro whose steps are running; a called macro runs at its own.
    speed: f64,
    library: Arc<Library>,
    held_buttons: Vec<MouseButton>,
    held_keys: Vec<Key>,
    /// When held keys are next re-sent (key repeat); `None` while nothing is held.
    repeat_at: Option<Duration>,
    /// Keys held across steps by a "hold down" step, until its matching release.
    sticky: Vec<Key>,
    actions: u64,
}

impl Runner {
    fn run(&mut self, m: &Macro, countdown_ms: u32) -> Result<(), Halt> {
        if countdown_ms > 0 {
            let began = Instant::now();
            let end = self.clock.now() + Duration::from_millis(countdown_ms as u64);
            loop {
                let now = self.clock.now();
                if now >= end {
                    break;
                }
                self.progress.lock().unwrap().countdown_ms = (end - now).as_millis() as u32;
                self.clock.sleep_until((now + Duration::from_millis(50)).min(end))?;
            }
            // Restart the clock so run timing (and the elapsed time shown) starts at zero.
            self.clock = Clock::new(self.clock.controls());
            self.offset_ms = began.elapsed().as_millis() as u64;
            self.sync_pause_total();
        }
        let warning = (self.guard.target_warning)();
        {
            let mut p = self.progress.lock().unwrap();
            p.phase = Phase::Running;
            p.countdown_ms = 0;
            p.warning = warning;
        }
        self.passes(m, |p, pass| p.cycle = pass)
    }

    /// Run `m`'s steps `m.repeat` times (0: until stopped), reporting each pass.
    fn passes(&mut self, m: &Macro, report: fn(&mut Progress, u32)) -> Result<(), Halt> {
        if !has_enabled(&m.steps) {
            return Ok(());
        }
        let mut pass = 0u32;
        loop {
            pass += 1;
            let began = self.clock.now();
            report(&mut self.progress.lock().unwrap(), pass);
            self.run_steps(&m.steps)?;
            if m.repeat != 0 && pass >= m.repeat {
                return Ok(());
            }
            self.wait_until(began + MIN_LOOP_PERIOD)?;
        }
    }

    /// A Run macro step: the called macro runs as it does on its own (its repeat count
    /// and speed), then the caller carries on. Held keys and buttons, pause and stop
    /// carry through because it is the same run.
    fn call(&mut self, id: &str, macro_id: &str) -> Result<(), Halt> {
        let library = self.library.clone();
        let Some(callee) = library.get(macro_id) else {
            return Err(Halt::Invalid("Stopped: a Run macro step points at a macro that no longer exists.".into()));
        };
        {
            let mut p = self.progress.lock().unwrap();
            // The macro started is one level; refuse before recursing past the limit.
            if p.calls.len() + 1 >= chain::MAX_DEPTH {
                return Err(Halt::Invalid(format!("Stopped: macros can run other macros at most {} deep.", chain::MAX_DEPTH)));
            }
            p.calls.push(CallFrame {
                id: id.to_string(),
                macro_id: callee.id.clone(),
                macro_name: callee.name.clone(),
                cycle: 0,
                cycles: callee.repeat,
            });
        }
        let caller_speed = std::mem::replace(&mut self.speed, clamp_speed(callee.speed));
        let result = self.passes(callee, |p, pass| {
            if let Some(f) = p.calls.last_mut() {
                f.cycle = pass;
            }
        });
        self.speed = caller_speed;
        self.progress.lock().unwrap().calls.pop();
        result
    }

    fn scaled(&self, ms: u32) -> Duration {
        Duration::from_secs_f64(ms as f64 / 1000.0 / self.speed)
    }

    fn jitter(&self, ms: u32, jitter_ms: u32) -> u32 {
        if jitter_ms == 0 {
            return ms;
        }
        let j = jitter_ms as i64;
        (ms as i64 + fastrand::i64(-j..=j)).max(0) as u32
    }

    fn sleep_ms(&mut self, ms: u32) -> Result<(), Halt> {
        if ms > 0 {
            let deadline = self.clock.now() + self.scaled(ms);
            self.wait_until(deadline)?;
        }
        Ok(())
    }

    /// Sleep until `deadline`, re-sending held keys meanwhile the way a keyboard does.
    /// A physically held key keeps reporting "down" (key repeat); many games treat a key
    /// whose repeats stop as released, so a held key must keep repeating, including while
    /// other keys are tapped.
    fn wait_until(&mut self, deadline: Duration) -> Result<(), Halt> {
        loop {
            match self.repeat_at {
                Some(at) if !self.held_keys.is_empty() && at < deadline => {
                    self.clock.sleep_until(at)?;
                    for k in self.held_keys.clone() {
                        self.sink.key(k, true);
                    }
                    self.repeat_at = Some(at + KEY_REPEAT_EVERY);
                }
                _ => return Ok(self.clock.sleep_until(deadline)?),
            }
        }
    }

    /// Tell the progress ticker how much wall time to leave out of "elapsed".
    fn sync_pause_total(&self) {
        let excluded = self.offset_ms + self.clock.paused_total().as_millis() as u64;
        self.paused_ms.store(excluded, Ordering::Relaxed);
    }

    fn enter(&mut self, id: &str) -> Result<(), Halt> {
        self.clock.check()?;
        self.sync_pause_total();
        let mut p = self.progress.lock().unwrap();
        p.step_id = Some(id.to_string());
        p.actions = self.actions;
        Ok(())
    }

    fn guard_point(&self, p: Point) -> Result<(), Halt> {
        if (self.guard.point_is_self)(p) {
            return Err(Halt::SelfTarget(
                "Stopped: the next click would have landed on Automata itself. Move the mouse to your target during the countdown, or set a position on the step.".into(),
            ));
        }
        Ok(())
    }

    fn guard_focus(&self) -> Result<(), Halt> {
        if (self.guard.focus_is_self)() {
            return Err(Halt::SelfTarget(
                "Stopped: Automata was the active window, so key presses would have gone into Automata. Switch to your target window during the countdown.".into(),
            ));
        }
        Ok(())
    }

    fn press(&mut self, b: MouseButton) {
        self.sink.button(b, true);
        if !self.held_buttons.contains(&b) {
            self.held_buttons.push(b);
        }
    }

    fn release(&mut self, b: MouseButton) {
        self.sink.button(b, false);
        self.held_buttons.retain(|h| *h != b);
    }

    fn key_down(&mut self, k: Key) {
        self.sink.key(k, true);
        if !self.held_keys.contains(&k) {
            self.held_keys.push(k);
        }
        // The first held key starts the repeat after the usual delay. Later presses don't
        // restart it, so a held key keeps repeating while others are tapped.
        if self.repeat_at.is_none() {
            self.repeat_at = Some(self.clock.now() + KEY_REPEAT_DELAY);
        }
    }

    fn key_up(&mut self, k: Key) {
        self.sink.key(k, false);
        self.held_keys.retain(|h| *h != k);
        if self.held_keys.is_empty() {
            self.repeat_at = None;
        } else {
            // Re-assert keys held by a "hold down" step, so releasing a tapped key never
            // reads as releasing the held one. (Not the rest of a combo being released.)
            for h in self.sticky.clone() {
                if h != k && self.held_keys.contains(&h) {
                    self.sink.key(h, true);
                }
            }
        }
    }

    fn release_all(&mut self) {
        for k in std::mem::take(&mut self.held_keys).into_iter().rev() {
            self.sink.key(k, false);
        }
        for b in std::mem::take(&mut self.held_buttons).into_iter().rev() {
            self.sink.button(b, false);
        }
    }

    fn run_steps(&mut self, steps: &[Step]) -> Result<(), Halt> {
        for step in steps.iter().filter(|s| s.enabled) {
            self.enter(&step.id)?;
            self.run_action(&step.id, &step.action)?;
        }
        Ok(())
    }

    fn run_action(&mut self, id: &str, action: &Action) -> Result<(), Halt> {
        match action {
            Action::Click { button, count, interval_ms, hold_ms, at, jitter_px, jitter_ms } => {
                let mut next = self.clock.now();
                for i in 0..(*count).max(1) {
                    if i > 0 {
                        next += self.scaled(self.jitter(*interval_ms, *jitter_ms));
                        self.wait_until(next)?;
                    }
                    if let Some(p) = at {
                        let j = *jitter_px as i32;
                        let target = if j > 0 {
                            Point { x: p.x + fastrand::i32(-j..=j), y: p.y + fastrand::i32(-j..=j) }
                        } else {
                            *p
                        };
                        self.sink.move_to(target);
                    }
                    self.guard_point(self.sink.cursor_pos())?;
                    self.press(*button);
                    self.sleep_ms(*hold_ms)?;
                    self.release(*button);
                    self.actions += 1;
                    self.progress.lock().unwrap().actions = self.actions;
                }
            }
            Action::Press { button, at } => {
                if let Some(p) = at {
                    self.sink.move_to(*p);
                }
                self.guard_point(self.sink.cursor_pos())?;
                self.press(*button);
                self.actions += 1;
            }
            Action::Release { button, at } => {
                if let Some(p) = at {
                    self.sink.move_to(*p);
                }
                self.release(*button);
            }
            Action::Move { to, relative, duration_ms, curve } => {
                self.glide(*to, *relative, *duration_ms, *curve)?;
            }
            Action::Drag { button, from, to, duration_ms, curve, path, relative } => {
                if !path.is_empty() {
                    if !relative {
                        self.sink.move_to(path[0].pos());
                    }
                    self.guard_point(self.sink.cursor_pos())?;
                    self.press(*button);
                    self.follow(path, *relative)?;
                    self.release(*button);
                } else {
                    if let Some(f) = from {
                        self.sink.move_to(*f);
                    }
                    self.guard_point(self.sink.cursor_pos())?;
                    self.press(*button);
                    self.sleep_ms(DRAG_SETTLE_MS)?;
                    self.glide(*to, *relative, *duration_ms, *curve)?;
                    self.sleep_ms(DRAG_SETTLE_MS)?;
                    self.release(*button);
                }
                self.actions += 1;
            }
            Action::Path { samples, relative } => self.follow(samples, *relative)?,
            Action::Scroll { dx, dy, at } => {
                if let Some(p) = at {
                    self.sink.move_to(*p);
                }
                self.guard_point(self.sink.cursor_pos())?;
                self.sink.wheel(*dx, *dy);
                self.actions += 1;
            }
            Action::Key { keys, count, interval_ms, hold_ms } => {
                let combo = keys::parse_combo(keys).map_err(|e| Halt::Invalid(e))?;
                let mut next = self.clock.now();
                for i in 0..(*count).max(1) {
                    if i > 0 {
                        next += self.scaled(*interval_ms);
                        self.wait_until(next)?;
                    }
                    self.guard_focus()?;
                    for k in &combo {
                        self.key_down(*k);
                    }
                    self.sleep_ms(*hold_ms)?;
                    for k in combo.iter().rev() {
                        self.key_up(*k);
                    }
                    self.actions += 1;
                    self.progress.lock().unwrap().actions = self.actions;
                }
            }
            Action::KeyDown { keys } => {
                let combo = keys::parse_combo(keys).map_err(Halt::Invalid)?;
                self.guard_focus()?;
                for k in combo {
                    self.key_down(k);
                    if !self.sticky.contains(&k) {
                        self.sticky.push(k);
                    }
                }
                self.actions += 1;
            }
            Action::KeyUp { keys } => {
                let combo = keys::parse_combo(keys).map_err(Halt::Invalid)?;
                self.sticky.retain(|s| !combo.contains(s));
                for k in combo.into_iter().rev() {
                    self.key_up(k);
                }
            }
            Action::Type { text, delay_ms } => {
                let mut next = self.clock.now();
                for (i, ch) in text.chars().enumerate() {
                    if i > 0 {
                        next += self.scaled(*delay_ms);
                        self.wait_until(next)?;
                    }
                    self.guard_focus()?;
                    self.type_char(ch);
                    self.actions += 1;
                }
                self.progress.lock().unwrap().actions = self.actions;
            }
            Action::Wait { ms, jitter_ms } => {
                let ms = self.jitter(*ms, *jitter_ms);
                self.sleep_ms(ms)?;
            }
            Action::Repeat { times, steps } => {
                if !has_enabled(steps) {
                    return Ok(());
                }
                self.progress.lock().unwrap().loops.push(LoopFrame { id: id.to_string(), iteration: 0, times: *times });
                let mut i = 0u32;
                let result = loop {
                    i += 1;
                    let began = self.clock.now();
                    if let Some(f) = self.progress.lock().unwrap().loops.last_mut() {
                        f.iteration = i;
                    }
                    if let Err(e) = self.run_steps(steps) {
                        break Err(e);
                    }
                    if *times != 0 && i >= *times {
                        break Ok(());
                    }
                    if let Err(e) = self.wait_until(began + MIN_LOOP_PERIOD) {
                        break Err(e.into());
                    }
                };
                self.progress.lock().unwrap().loops.pop();
                result?;
            }
            Action::Call { macro_id } => self.call(id, macro_id)?,
        }
        Ok(())
    }

    fn type_char(&mut self, ch: char) {
        match self.sink.char_keys(ch) {
            Some(ck) => {
                let shift = Key { vk: 0xA0, extended: false };
                let ctrl = Key { vk: 0xA2, extended: false };
                let alt = Key { vk: 0xA4, extended: false };
                let mods: Vec<Key> = [(ck.ctrl, ctrl), (ck.alt, alt), (ck.shift, shift)]
                    .into_iter()
                    .filter_map(|(on, k)| on.then_some(k))
                    .collect();
                for k in &mods {
                    self.key_down(*k);
                }
                self.key_down(ck.key);
                self.key_up(ck.key);
                for k in mods.iter().rev() {
                    self.key_up(*k);
                }
            }
            None => self.sink.unicode(ch),
        }
    }

    /// Move along a curve to `to` (absolute) or by `to` (relative).
    fn glide(&mut self, to: Point, relative: bool, duration_ms: u32, curve: Curve) -> Result<(), Halt> {
        let origin = if relative { Point { x: 0, y: 0 } } else { self.sink.cursor_pos() };
        let points = motion::waypoints(origin, to, duration_ms, curve, fastrand::f64);
        let start = self.clock.now();
        if relative {
            for (at, dx, dy) in motion::relative_deltas(&points, origin) {
                self.wait_until(start + self.scaled(at))?;
                self.sink.move_by(dx, dy);
            }
        } else {
            for (at, p) in points {
                self.wait_until(start + self.scaled(at))?;
                self.sink.move_to(p);
            }
        }
        Ok(())
    }

    /// Replay recorded samples with their original timing.
    fn follow(&mut self, samples: &[Sample], relative: bool) -> Result<(), Halt> {
        let Some(first) = samples.first() else { return Ok(()) };
        let start = self.clock.now();
        let t0 = first.t();
        for s in samples {
            self.wait_until(start + self.scaled(s.t().saturating_sub(t0)))?;
            if relative {
                if s.3 != 0 || s.4 != 0 {
                    self.sink.move_by(s.3, s.4);
                }
            } else {
                self.sink.move_to(s.pos());
            }
        }
        Ok(())
    }
}

fn clamp_speed(speed: f64) -> f64 {
    if speed.is_finite() && speed > 0.0 {
        speed.clamp(0.05, 50.0)
    } else {
        1.0
    }
}

/// Whether running `steps` would do anything; loops only count if their body does.
fn has_enabled(steps: &[Step]) -> bool {
    steps.iter().any(|s| {
        s.enabled
            && match &s.action {
                Action::Repeat { steps, .. } => has_enabled(steps),
                _ => true,
            }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::new_id;
    use std::sync::mpsc;

    #[derive(Debug, Clone, PartialEq)]
    enum Ev {
        MoveTo(i32, i32),
        MoveBy(i32, i32),
        Button(MouseButton, bool),
        Wheel(i32, i32),
        Key(u16, bool),
        Unicode(char),
    }

    #[derive(Default)]
    struct Log {
        events: Mutex<Vec<(Instant, Ev)>>,
        pos: Mutex<Point>,
    }

    impl Log {
        fn evs(&self) -> Vec<Ev> {
            self.events.lock().unwrap().iter().map(|(_, e)| e.clone()).collect()
        }
        fn push(&self, e: Ev) {
            self.events.lock().unwrap().push((Instant::now(), e));
        }
    }

    impl Sink for Log {
        fn cursor_pos(&self) -> Point {
            *self.pos.lock().unwrap()
        }
        fn move_to(&self, p: Point) {
            *self.pos.lock().unwrap() = p;
            self.push(Ev::MoveTo(p.x, p.y));
        }
        fn move_by(&self, dx: i32, dy: i32) {
            self.push(Ev::MoveBy(dx, dy));
        }
        fn button(&self, b: MouseButton, down: bool) {
            self.push(Ev::Button(b, down));
        }
        fn wheel(&self, dx: i32, dy: i32) {
            self.push(Ev::Wheel(dx, dy));
        }
        fn key(&self, k: Key, down: bool) {
            self.push(Ev::Key(k.vk, down));
        }
        fn char_keys(&self, ch: char) -> Option<CharKeys> {
            if ch.is_ascii_alphabetic() {
                let vk = ch.to_ascii_uppercase() as u16;
                Some(CharKeys { key: Key { vk, extended: false }, shift: ch.is_ascii_uppercase(), ctrl: false, alt: false })
            } else {
                None
            }
        }
        fn unicode(&self, ch: char) {
            self.push(Ev::Unicode(ch));
        }
    }

    fn step(action: Action) -> Step {
        Step::new(new_id(), action)
    }

    fn mac(steps: Vec<Step>) -> Macro {
        Macro { id: "m".into(), name: "Test".into(), steps, repeat: 1, speed: 1.0, hotkey: None, created: 0, updated: 0 }
    }

    fn click(count: u32, interval_ms: u32) -> Action {
        Action::Click { button: MouseButton::Left, count, interval_ms, hold_ms: 0, at: None, jitter_px: 0, jitter_ms: 0 }
    }

    /// Runs a macro to completion and returns the log plus how it ended.
    fn run_with(m: Macro, guard: Guard, stop_after: Option<Duration>) -> (Arc<Log>, RunEnded) {
        let (log, end, _) = run_in(m, Vec::new(), guard, stop_after);
        (log, end)
    }

    /// Runs a macro that may call the `library` macros; also returns every progress tick.
    fn run_in(m: Macro, library: Vec<Macro>, guard: Guard, stop_after: Option<Duration>) -> (Arc<Log>, RunEnded, Vec<Progress>) {
        let log = Arc::new(Log::default());
        let (tx, rx) = mpsc::channel();
        let tx = Mutex::new(tx);
        let ticks = Arc::new(Mutex::new(Vec::new()));
        let seen = ticks.clone();
        let emit: Emit = Arc::new(move |e| match e {
            EngineEvent::Ended(end) => tx.lock().unwrap().send(end).unwrap(),
            EngineEvent::Progress(p) => seen.lock().unwrap().push(p),
            EngineEvent::Started(_) => {}
        });
        let engine = Engine::new(log.clone(), guard, emit);
        engine.start(m, library.into_iter().map(|c| (c.id.clone(), c)).collect(), 0).unwrap();
        if let Some(d) = stop_after {
            std::thread::sleep(d);
            engine.stop();
        }
        let end = rx.recv_timeout(Duration::from_secs(10)).expect("run ended");
        let ticks = ticks.lock().unwrap().clone();
        (log, end, ticks)
    }

    fn named(id: &str, steps: Vec<Step>, repeat: u32) -> Macro {
        Macro { id: id.into(), name: id.to_uppercase(), steps, repeat, speed: 1.0, hotkey: None, created: 0, updated: 0 }
    }

    fn call(id: &str) -> Step {
        step(Action::Call { macro_id: id.into() })
    }

    fn key(keys: &str) -> Action {
        Action::Key { keys: keys.into(), count: 1, interval_ms: 0, hold_ms: 0 }
    }

    #[test]
    fn called_macros_run_in_order_with_their_own_repeat_counts() {
        // A presses A, runs B, presses D. B runs twice: press B, then run C (press C).
        let c = named("c", vec![step(key("C"))], 1);
        let b = named("b", vec![step(key("B")), call("c")], 2);
        let a = named("a", vec![step(key("A")), call("b"), step(key("D"))], 1);
        let (log, end, _) = run_in(a, vec![b, c], Guard::none(), None);
        assert_eq!(end.reason, EndReason::Finished);
        assert_eq!(end.cycles, 1, "cycles count the started macro's passes only");
        let downs: Vec<u16> = log.evs().iter().filter_map(|e| if let Ev::Key(vk, true) = e { Some(*vk) } else { None }).collect();
        assert_eq!(downs, vec![0x41, 0x42, 0x43, 0x42, 0x43, 0x44]);
    }

    #[test]
    fn progress_names_the_called_macro_and_its_pass() {
        let b = named("b", vec![step(Action::Wait { ms: 150, jitter_ms: 0 })], 2);
        let a = named("a", vec![call("b")], 1);
        let call_id = a.steps[0].id.clone();
        let (_, end, ticks) = run_in(a, vec![b.clone()], Guard::none(), None);
        assert_eq!(end.reason, EndReason::Finished);
        let inside: Vec<&Progress> = ticks.iter().filter(|p| !p.calls.is_empty()).collect();
        assert!(!inside.is_empty(), "no tick inside the call");
        let f = &inside[0].calls[0];
        assert_eq!((f.id.as_str(), f.macro_id.as_str(), f.macro_name.as_str(), f.cycles), (call_id.as_str(), "b", "B", 2));
        assert_eq!(inside[0].step_id.as_deref(), Some(b.steps[0].id.as_str()), "the step is the callee's");
        assert!(inside.iter().any(|p| p.calls[0].cycle == 2), "the callee's second pass is reported");
    }

    #[test]
    fn stopping_inside_a_called_macro_releases_what_it_holds() {
        let b = named("b", vec![step(Action::KeyDown { keys: "W".into() }), step(Action::Wait { ms: 10_000, jitter_ms: 0 })], 1);
        let a = named("a", vec![call("b"), step(key("Z"))], 1);
        let begin = Instant::now();
        let (log, end, _) = run_in(a, vec![b], Guard::none(), Some(Duration::from_millis(60)));
        assert_eq!(end.reason, EndReason::Stopped);
        assert!(begin.elapsed() < Duration::from_millis(500), "stop is prompt");
        let evs = log.evs();
        assert_eq!(evs.last(), Some(&Ev::Key(0x57, false)), "W released: {evs:?}");
        assert!(!evs.contains(&Ev::Key(0x5A, true)), "the caller did not carry on");
    }

    #[test]
    fn a_called_macro_runs_at_its_own_speed() {
        let mut b = named("b", vec![step(Action::Wait { ms: 200, jitter_ms: 0 })], 1);
        b.speed = 4.0;
        let mut a = named("a", vec![call("b"), step(Action::Wait { ms: 100, jitter_ms: 0 })], 1);
        a.speed = 1.0;
        let begin = Instant::now();
        let _ = run_in(a, vec![b], Guard::none(), None);
        // 200 ms at 4x plus the caller's own 100 ms at 1x.
        let took = begin.elapsed();
        assert!(took >= Duration::from_millis(150) && took < Duration::from_millis(260), "{took:?}");
    }

    #[test]
    fn a_missing_or_runaway_call_ends_the_run_with_an_error() {
        let (_, end, _) = run_in(named("a", vec![call("gone")], 1), vec![], Guard::none(), None);
        assert_eq!(end.reason, EndReason::Error);
        assert!(end.message.unwrap().contains("no longer exists"));

        // An unchecked library with a cycle stops at the depth limit instead of overflowing.
        let loopy = named("b", vec![call("b")], 1);
        let (_, end, _) = run_in(named("a", vec![call("b")], 1), vec![loopy], Guard::none(), None);
        assert_eq!(end.reason, EndReason::Error);
        assert!(end.message.unwrap().contains("deep"));
    }

    #[test]
    fn click_15_wait_click_15() {
        let m = mac(vec![
            step(click(15, 10)),
            step(Action::Wait { ms: 50, jitter_ms: 0 }),
            step(click(15, 10)),
        ]);
        let (log, end) = run_with(m, Guard::none(), None);
        assert_eq!(end.reason, EndReason::Finished);
        assert_eq!(end.actions, 30);
        let downs = log.evs().iter().filter(|e| **e == Ev::Button(MouseButton::Left, true)).count();
        assert_eq!(downs, 30);

        // The gap between the two bursts is the wait; clicks inside a burst are 10 ms apart.
        let times: Vec<Instant> = log
            .events
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, e)| *e == Ev::Button(MouseButton::Left, true))
            .map(|(t, _)| *t)
            .collect();
        // Upper bounds are loose because tests share the CPU; lower bounds are exact.
        let burst = times[14] - times[0];
        assert!(burst >= Duration::from_millis(140) && burst < Duration::from_millis(200), "{burst:?}");
        let gap = times[15] - times[14];
        assert!(gap >= Duration::from_millis(50) && gap < Duration::from_millis(100), "{gap:?}");
    }

    #[test]
    fn nested_loops_multiply() {
        let inner = step(Action::Repeat { times: 3, steps: vec![step(click(1, 0))] });
        let outer = step(Action::Repeat { times: 4, steps: vec![inner, step(Action::Key { keys: "Space".into(), count: 1, interval_ms: 0, hold_ms: 0 })] });
        let mut m = mac(vec![outer]);
        m.repeat = 2;
        let (log, end) = run_with(m, Guard::none(), None);
        assert_eq!(end.reason, EndReason::Finished);
        assert_eq!(end.cycles, 2);
        let clicks = log.evs().iter().filter(|e| **e == Ev::Button(MouseButton::Left, true)).count();
        let spaces = log.evs().iter().filter(|e| **e == Ev::Key(0x20, true)).count();
        assert_eq!(clicks, 2 * 4 * 3);
        assert_eq!(spaces, 2 * 4);
    }

    #[test]
    fn disabled_steps_are_skipped() {
        let mut off = step(click(5, 0));
        off.enabled = false;
        let (log, _) = run_with(mac(vec![off, step(click(1, 0))]), Guard::none(), None);
        assert_eq!(log.evs().iter().filter(|e| matches!(e, Ev::Button(_, true))).count(), 1);
    }

    #[test]
    fn combos_press_in_order_and_release_in_reverse() {
        let (log, _) = run_with(mac(vec![step(Action::Key { keys: "ctrl+shift+s".into(), count: 1, interval_ms: 0, hold_ms: 0 })]), Guard::none(), None);
        assert_eq!(
            log.evs(),
            vec![Ev::Key(0xA2, true), Ev::Key(0xA0, true), Ev::Key(0x53, true), Ev::Key(0x53, false), Ev::Key(0xA0, false), Ev::Key(0xA2, false)]
        );
    }

    #[test]
    fn stopping_mid_hold_releases_everything() {
        let m = mac(vec![
            step(Action::KeyDown { keys: "W".into() }),
            step(Action::Press { button: MouseButton::Right, at: None }),
            step(Action::Wait { ms: 10_000, jitter_ms: 0 }),
        ]);
        let begin = Instant::now();
        let (log, end) = run_with(m, Guard::none(), Some(Duration::from_millis(50)));
        assert_eq!(end.reason, EndReason::Stopped);
        assert!(begin.elapsed() < Duration::from_millis(500), "stop is prompt");
        let evs = log.evs();
        assert!(evs.contains(&Ev::Key(0x57, false)), "W released: {evs:?}");
        assert!(evs.contains(&Ev::Button(MouseButton::Right, false)), "right button released");
    }

    /// The user's "KCD Vitality Farm": hold Up, tap Space, release Up. A game must keep
    /// seeing Up held the whole time, like a real keyboard reports it.
    #[test]
    fn held_key_stays_held_and_repeats_while_other_keys_are_tapped() {
        let m = mac(vec![
            step(Action::KeyDown { keys: "Up".into() }),
            step(Action::Wait { ms: 150, jitter_ms: 0 }),
            step(Action::Key { keys: "Space".into(), count: 4, interval_ms: 200, hold_ms: 0 }),
            step(Action::KeyUp { keys: "Up".into() }),
        ]);
        let (log, _) = run_with(m, Guard::none(), None);
        let evs = log.evs();
        let up_down = Ev::Key(0x26, true);
        let up_up = Ev::Key(0x26, false);
        // Released exactly once, at the very end.
        assert_eq!(evs.iter().filter(|e| **e == up_up).count(), 1);
        assert_eq!(evs.last(), Some(&up_up));
        // Repeated like a held key (about 750 ms held: first repeat at 300 ms, then every 33 ms).
        let repeats = evs.iter().filter(|e| **e == up_down).count();
        assert!(repeats >= 10, "Up was only sent down {repeats} times");
        // Every Space release is followed straight away by Up re-asserted.
        for (i, e) in evs.iter().enumerate() {
            if *e == Ev::Key(0x20, false) {
                assert_eq!(evs.get(i + 1), Some(&up_down), "Up not re-asserted after Space at {i}: {evs:?}");
            }
        }
    }

    #[test]
    fn nothing_repeats_when_nothing_is_held() {
        let (log, _) = run_with(mac(vec![step(Action::Key { keys: "A".into(), count: 1, interval_ms: 0, hold_ms: 0 }), step(Action::Wait { ms: 400, jitter_ms: 0 })]), Guard::none(), None);
        assert_eq!(log.evs(), vec![Ev::Key(0x41, true), Ev::Key(0x41, false)]);
    }

    #[test]
    fn infinite_loop_runs_until_stopped() {
        let mut m = mac(vec![step(Action::Repeat { times: 0, steps: vec![step(click(1, 0)), step(Action::Wait { ms: 5, jitter_ms: 0 })] })]);
        m.repeat = 1;
        let (log, end) = run_with(m, Guard::none(), Some(Duration::from_millis(100)));
        assert_eq!(end.reason, EndReason::Stopped);
        let clicks = log.evs().iter().filter(|e| matches!(e, Ev::Button(_, true))).count();
        assert!(clicks > 5, "{clicks}");
    }

    #[test]
    fn empty_forever_loop_does_not_spin() {
        let mut m = mac(vec![step(Action::Repeat { times: 0, steps: vec![] })]);
        m.repeat = 0;
        // Macro-level forever with nothing enabled finishes immediately.
        let (_, end) = run_with(m, Guard::none(), None);
        assert_eq!(end.reason, EndReason::Finished);
    }

    #[test]
    fn guard_stops_clicks_on_automata_itself() {
        let guard = Guard { point_is_self: Box::new(|p| p.x < 100), ..Guard::none() };
        let m = mac(vec![step(Action::Click {
            button: MouseButton::Left,
            count: 3,
            interval_ms: 0,
            hold_ms: 0,
            at: Some(Point { x: 50, y: 50 }),
            jitter_px: 0,
            jitter_ms: 0,
        })]);
        let (log, end) = run_with(m, guard, None);
        assert_eq!(end.reason, EndReason::SelfTarget);
        assert!(!log.evs().iter().any(|e| matches!(e, Ev::Button(..))), "no click was sent");
    }

    #[test]
    fn typing_uses_layout_keys_and_falls_back_to_unicode() {
        let (log, _) = run_with(mac(vec![step(Action::Type { text: "Hi→".into(), delay_ms: 0 })]), Guard::none(), None);
        assert_eq!(
            log.evs(),
            vec![
                Ev::Key(0xA0, true),
                Ev::Key(0x48, true),
                Ev::Key(0x48, false),
                Ev::Key(0xA0, false),
                Ev::Key(0x49, true),
                Ev::Key(0x49, false),
                Ev::Unicode('→'),
            ]
        );
    }

    #[test]
    fn relative_paths_replay_raw_deltas() {
        let samples = vec![Sample(0, 0, 0, 0, 0), Sample(8, 0, 0, 5, -2), Sample(16, 0, 0, 7, 1)];
        let (log, _) = run_with(mac(vec![step(Action::Path { samples, relative: true })]), Guard::none(), None);
        assert_eq!(log.evs(), vec![Ev::MoveBy(5, -2), Ev::MoveBy(7, 1)]);
    }

    #[test]
    fn speed_scales_waits() {
        let mut m = mac(vec![step(Action::Wait { ms: 200, jitter_ms: 0 })]);
        m.speed = 4.0;
        let begin = Instant::now();
        let _ = run_with(m, Guard::none(), None);
        let took = begin.elapsed();
        assert!(took >= Duration::from_millis(50) && took < Duration::from_millis(120), "{took:?}");
    }

    #[test]
    fn a_second_run_is_refused_while_one_is_active() {
        let engine = Engine::new(Arc::new(Log::default()), Guard::none(), Arc::new(|_| {}));
        engine.start(mac(vec![step(Action::Wait { ms: 500, jitter_ms: 0 })]), Library::new(), 0).unwrap();
        assert!(engine.start(mac(vec![]), Library::new(), 0).is_err());
        engine.stop();
    }
}
