//! Turns a raw recording into steps a person can read and edit.
//!
//! The recorder captures every button, key and (sampled) mouse movement with timestamps.
//! This module rebuilds intent from that stream:
//!
//! * down/up with no movement → **Click** (at the position, or "here" in a game where the
//!   cursor is captured), and quick repeats at one spot merge into "Click ×N every …"
//! * down, movement, up → **Drag** carrying its exact path
//! * movement between actions → **Path** (absolute on the desktop, raw deltas in games)
//! * modifier + key → **Key "Ctrl+S"**, short single-character presses → **Type "hello"**
//! * keys held across other input (W held while clicking) → **Key down … Key up**
//! * gaps between actions → **Wait**
//!
//! It is pure: the keyboard layout is injected, so behaviour is fully unit-tested.

use std::collections::HashSet;

use serde::Deserialize;

use crate::keys::{self, Key};
use crate::model::{Action, Curve, MouseButton, Point, Sample, Step};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RawEvent {
    /// Sampled movement: absolute position plus raw device motion since the last sample.
    /// `hidden` is true when the cursor was hidden (a game had captured it).
    Move { t: u32, x: i32, y: i32, dx: i32, dy: i32, hidden: bool },
    Button { t: u32, button: MouseButton, down: bool, x: i32, y: i32, hidden: bool },
    /// `delta` in wheel units (120 per notch, positive = away from the user / right).
    Wheel { t: u32, delta: i32, horizontal: bool, x: i32, y: i32 },
    Key { t: u32, vk: u16, extended: bool, down: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Options {
    /// Keep mouse movement between actions (paths). Off gives clean "click at X,Y" steps.
    pub keep_moves: bool,
    /// Keep pauses exactly as recorded. Off caps each pause at `COMPACT_WAIT_MS`.
    pub keep_waits: bool,
    /// Merge runs of short single-character key presses into a Type step.
    pub merge_typing: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options { keep_moves: true, keep_waits: true, merge_typing: true }
    }
}

/// What character a key produces on the user's keyboard layout.
pub trait Layout {
    fn char_for(&self, vk: u16, shift: bool) -> Option<char>;
}

/// Movement within this many pixels still counts as a click, not a drag.
const CLICK_SLOP_PX: i32 = 3;
/// Clicks at the same spot closer together than this merge into one repeated click.
const CLICK_MERGE_MS: u32 = 500;
/// Pauses shorter than this are timing noise, not intent.
const MIN_WAIT_MS: u32 = 20;
/// Longest pause kept when `keep_waits` is off.
pub const COMPACT_WAIT_MS: u32 = 250;
/// Wheel events closer together than this are one scroll gesture.
const WHEEL_MERGE_MS: u32 = 200;
/// A key press longer than this is a deliberate hold, not typing.
const TYPING_MAX_HOLD_MS: u32 = 300;
/// Keystrokes further apart than this are separate actions, not one typed word.
const TYPING_MAX_GAP_MS: u32 = 1500;

#[derive(Debug, Clone)]
struct Unit {
    start: u32,
    end: u32,
    action: Action,
}

#[derive(Debug, Clone)]
enum Prim {
    Unit(Unit),
    Down { t: u32, key: Key },
    Up { t: u32, key: Key },
}

struct Held {
    button: MouseButton,
    t: u32,
    at: Point,
    hidden: bool,
    moves: Vec<RawEvent>,
}

pub fn to_steps(events: &[RawEvent], opts: &Options, layout: &dyn Layout, mut new_id: impl FnMut() -> String) -> Vec<Step> {
    let prims = primitives(events, opts);
    let units = collapse_keys(prims);
    let units = merge_clicks(units);
    let units = if opts.merge_typing { merge_typing(units, layout) } else { units };
    let units = merge_key_repeats(units);

    let mut steps = Vec::with_capacity(units.len() * 2);
    let mut prev_end: Option<u32> = None;
    for u in units {
        if let Some(end) = prev_end {
            let gap = u.start.saturating_sub(end);
            if gap >= MIN_WAIT_MS {
                let ms = round10(if opts.keep_waits { gap } else { gap.min(COMPACT_WAIT_MS) });
                steps.push(Step::new(new_id(), Action::Wait { ms, jitter_ms: 0 }));
            }
        }
        prev_end = Some(u.end.max(u.start));
        steps.push(Step::new(new_id(), u.action));
    }
    steps
}

fn round10(ms: u32) -> u32 {
    ((ms + 5) / 10 * 10).max(10)
}

fn majority_hidden(moves: &[RawEvent]) -> bool {
    let hidden = moves.iter().filter(|m| matches!(m, RawEvent::Move { hidden: true, .. })).count();
    hidden * 2 > moves.len()
}

/// Build samples for a run of moves, timed from `t0`. In relative mode a path only needs
/// the deltas; in absolute mode the positions.
fn samples(moves: &[RawEvent], t0: u32) -> Vec<Sample> {
    moves
        .iter()
        .filter_map(|m| match *m {
            RawEvent::Move { t, x, y, dx, dy, .. } => Some(Sample(t.saturating_sub(t0), x, y, dx, dy)),
            _ => None,
        })
        .collect()
}

/// Whether the mouse travelled further than click slop: away from `origin` (or the first
/// sample) on the desktop, or in summed raw motion in a game.
fn moved(moves: &[RawEvent], origin: Option<Point>, relative: bool) -> bool {
    let mut points = moves.iter().filter_map(|m| match *m {
        RawEvent::Move { x, y, dx, dy, .. } => Some((Point { x, y }, dx, dy)),
        _ => None,
    });
    if relative {
        return points.map(|(_, dx, dy)| dx.abs() + dy.abs()).sum::<i32>() > CLICK_SLOP_PX;
    }
    let Some(origin) = origin.or_else(|| moves.iter().find_map(|m| if let RawEvent::Move { x, y, .. } = *m { Some(Point { x, y }) } else { None })) else {
        return false;
    };
    points.any(|(p, _, _)| (p.x - origin.x).abs() > CLICK_SLOP_PX || (p.y - origin.y).abs() > CLICK_SLOP_PX)
}

/// Pass 1: mouse gestures become units; keys stay as raw downs and ups.
fn primitives(events: &[RawEvent], opts: &Options) -> Vec<Prim> {
    let mut out: Vec<Prim> = Vec::new();
    let mut pending: Vec<RawEvent> = Vec::new();
    let mut held: Option<Held> = None;
    let mut keys_down: HashSet<u16> = HashSet::new();
    // (start, end, dx notches*120, dy notches*120, at)
    let mut wheel: Option<(u32, u32, i32, i32, Point)> = None;

    let flush_wheel = |out: &mut Vec<Prim>, wheel: &mut Option<(u32, u32, i32, i32, Point)>| {
        if let Some((start, end, h, v, at)) = wheel.take() {
            let notches = |units: i32| -> i32 {
                if units == 0 {
                    0
                } else {
                    let n = (units as f64 / 120.0).round() as i32;
                    if n == 0 { units.signum() } else { n }
                }
            };
            // Wheel "away from the user" is positive; our steps say positive = down.
            out.push(Prim::Unit(Unit { start, end, action: Action::Scroll { dx: notches(h), dy: -notches(v), at: Some(at) } }));
        }
    };

    let flush_moves = |out: &mut Vec<Prim>, pending: &mut Vec<RawEvent>| {
        if pending.is_empty() {
            return;
        }
        let moves = std::mem::take(pending);
        let relative = majority_hidden(&moves);
        if opts.keep_moves && moved(&moves, None, relative) {
            let RawEvent::Move { t: t0, .. } = moves[0] else { return };
            let RawEvent::Move { t: t1, .. } = moves[moves.len() - 1] else { return };
            out.push(Prim::Unit(Unit { start: t0, end: t1, action: Action::Path { samples: samples(&moves, t0), relative } }));
        }
    };

    // A held button interrupted by something that is not its own release becomes an
    // explicit press, followed by whatever movement happened while it was down.
    let break_hold = |out: &mut Vec<Prim>, held: &mut Option<Held>| {
        if let Some(h) = held.take() {
            let at = (!h.hidden).then_some(h.at);
            out.push(Prim::Unit(Unit { start: h.t, end: h.t, action: Action::Press { button: h.button, at } }));
            let relative = h.hidden || majority_hidden(&h.moves);
            if moved(&h.moves, Some(h.at), relative) {
                let t0 = h.t;
                let t1 = match h.moves.last() {
                    Some(RawEvent::Move { t, .. }) => *t,
                    _ => t0,
                };
                out.push(Prim::Unit(Unit { start: t0, end: t1, action: Action::Path { samples: samples(&h.moves, t0), relative } }));
            }
        }
    };

    for ev in events {
        match *ev {
            RawEvent::Move { .. } => match held.as_mut() {
                Some(h) => h.moves.push(*ev),
                None => pending.push(*ev),
            },
            RawEvent::Wheel { t, delta, horizontal, x, y } => {
                if held.is_none() {
                    flush_moves(&mut out, &mut pending);
                }
                let at = Point { x, y };
                let same_gesture = matches!(wheel, Some((_, end, _, _, p)) if t.saturating_sub(end) <= WHEEL_MERGE_MS && p == at);
                if !same_gesture {
                    flush_wheel(&mut out, &mut wheel);
                }
                let w = wheel.get_or_insert((t, t, 0, 0, at));
                w.1 = t;
                if horizontal {
                    w.2 += delta;
                } else {
                    w.3 += delta;
                }
            }
            RawEvent::Button { t, button, down: true, x, y, hidden } => {
                flush_wheel(&mut out, &mut wheel);
                flush_moves(&mut out, &mut pending);
                break_hold(&mut out, &mut held);
                held = Some(Held { button, t, at: Point { x, y }, hidden, moves: Vec::new() });
            }
            RawEvent::Button { t, button, down: false, x, y, hidden } => {
                flush_wheel(&mut out, &mut wheel);
                match held.take() {
                    Some(h) if h.button == button => {
                        let relative = h.hidden || majority_hidden(&h.moves);
                        let duration = t.saturating_sub(h.t);
                        let released_away = !relative && ((x - h.at.x).abs() > CLICK_SLOP_PX || (y - h.at.y).abs() > CLICK_SLOP_PX);
                        if !released_away && !moved(&h.moves, Some(h.at), relative) {
                            let at = (!h.hidden).then_some(h.at);
                            out.push(Prim::Unit(Unit {
                                start: h.t,
                                end: t,
                                action: Action::Click { button, count: 1, interval_ms: 0, hold_ms: duration, at, jitter_px: 0, jitter_ms: 0 },
                            }));
                        } else {
                            let mut path = vec![Sample(0, h.at.x, h.at.y, 0, 0)];
                            path.extend(samples(&h.moves, h.t));
                            let to = if relative {
                                let (sx, sy) = path.iter().fold((0, 0), |(a, b), s| (a + s.3, b + s.4));
                                Point { x: sx, y: sy }
                            } else {
                                Point { x, y }
                            };
                            let keep_path = opts.keep_moves || relative;
                            out.push(Prim::Unit(Unit {
                                start: h.t,
                                end: t,
                                action: Action::Drag {
                                    button,
                                    from: (!relative).then_some(h.at),
                                    to,
                                    duration_ms: duration,
                                    curve: Curve::Ease,
                                    path: if keep_path { path } else { Vec::new() },
                                    relative,
                                },
                            }));
                        }
                    }
                    other => {
                        // Releasing a different button than the one held (a chord), or one
                        // pressed before recording started.
                        held = other;
                        if held.is_some() {
                            break_hold(&mut out, &mut held);
                        }
                        flush_moves(&mut out, &mut pending);
                        let at = (!hidden).then_some(Point { x, y });
                        out.push(Prim::Unit(Unit { start: t, end: t, action: Action::Release { button, at } }));
                    }
                }
            }
            RawEvent::Key { t, vk, extended, down } => {
                flush_wheel(&mut out, &mut wheel);
                if held.is_some() {
                    break_hold(&mut out, &mut held);
                } else {
                    flush_moves(&mut out, &mut pending);
                }
                let key = Key { vk, extended };
                if down {
                    if keys_down.insert(vk) {
                        out.push(Prim::Down { t, key });
                    }
                } else if keys_down.remove(&vk) {
                    out.push(Prim::Up { t, key });
                }
                // An up for a key pressed before recording began is dropped: replaying it
                // would release something the macro never pressed.
            }
        }
    }
    flush_wheel(&mut out, &mut wheel);
    // Trailing movement after the last action only matters in games (camera motion);
    // on the desktop it is the hand heading for the stop button.
    if majority_hidden(&pending) {
        flush_moves(&mut out, &mut pending);
    }
    // A button still held when recording stopped is dropped for the same reason.
    out
}

fn pair_of(prims: &[Prim], i: usize) -> Option<usize> {
    let Prim::Down { key, .. } = prims[i] else { return None };
    prims.iter().enumerate().skip(i + 1).find_map(|(j, p)| match p {
        Prim::Up { key: k, .. } if k.vk == key.vk => Some(j),
        _ => None,
    })
}

fn is_mod(p: &Prim) -> bool {
    matches!(p, Prim::Down { key, .. } | Prim::Up { key, .. } if keys::is_modifier(key.vk))
}

fn t_of(p: &Prim) -> u32 {
    match p {
        Prim::Unit(u) => u.start,
        Prim::Down { t, .. } | Prim::Up { t, .. } => *t,
    }
}

/// A modifier range (down at `i`, up at `j`) can be expressed as combos when everything
/// inside it is complete key presses: plain keys pressed and released back to back, or
/// nested modifier ranges that are themselves expressible.
fn absorbable(prims: &[Prim], i: usize, j: usize) -> bool {
    let mut idx = i + 1;
    while idx < j {
        match &prims[idx] {
            Prim::Down { key, .. } if !keys::is_modifier(key.vk) => {
                if pair_of(prims, idx) != Some(idx + 1) || idx + 1 >= j {
                    return false;
                }
                idx += 2;
            }
            Prim::Down { .. } => match pair_of(prims, idx) {
                Some(end) if end < j && absorbable(prims, idx, end) => idx = end + 1,
                _ => return false,
            },
            _ => return false,
        }
    }
    true
}

/// Emit combos for an absorbable modifier range. Returns whether any combo was emitted.
fn emit_range(prims: &[Prim], i: usize, j: usize, mods: &mut Vec<Key>, out: &mut Vec<Unit>) -> bool {
    let mut emitted = false;
    let mut idx = i + 1;
    while idx < j {
        match &prims[idx] {
            Prim::Down { t, key } if !keys::is_modifier(key.vk) => {
                let up_t = t_of(&prims[idx + 1]);
                let mut combo = mods.clone();
                combo.push(*key);
                out.push(Unit {
                    start: *t,
                    end: up_t,
                    action: Action::Key { keys: keys::format_combo(&combo), count: 1, interval_ms: 0, hold_ms: up_t.saturating_sub(*t) },
                });
                emitted = true;
                idx += 2;
            }
            Prim::Down { key, .. } => {
                let end = pair_of(prims, idx).expect("absorbable checked the pair");
                mods.push(*key);
                emitted |= emit_range(prims, idx, end, mods, out);
                mods.pop();
                idx = end + 1;
            }
            _ => unreachable!("absorbable checked the range"),
        }
    }
    emitted
}

/// Pass 2: rebuild key presses and combos from raw downs and ups.
fn collapse_keys(prims: Vec<Prim>) -> Vec<Unit> {
    let mut out = Vec::with_capacity(prims.len());
    let mut open: HashSet<u16> = HashSet::new();
    let mut idx = 0;
    while idx < prims.len() {
        match &prims[idx] {
            Prim::Unit(u) => {
                out.push(u.clone());
                idx += 1;
            }
            Prim::Down { t, key } => {
                let pair = pair_of(&prims, idx);
                match pair {
                    Some(j) if is_mod(&prims[idx]) && absorbable(&prims, idx, j) => {
                        let mut mods = vec![*key];
                        let before = out.len();
                        if !emit_range(&prims, idx, j, &mut mods, &mut out) {
                            // Modifiers tapped on their own (e.g. Ctrl+Shift to switch layout).
                            out.truncate(before);
                            let tapped: Vec<Key> =
                                prims[idx..=j].iter().filter_map(|p| if let Prim::Down { key, .. } = p { Some(*key) } else { None }).collect();
                            let up_t = t_of(&prims[j]);
                            out.push(Unit {
                                start: *t,
                                end: up_t,
                                action: Action::Key { keys: keys::format_combo(&tapped), count: 1, interval_ms: 0, hold_ms: up_t.saturating_sub(*t) },
                            });
                        }
                        idx = j + 1;
                    }
                    Some(j) if !is_mod(&prims[idx]) && j == idx + 1 => {
                        let up_t = t_of(&prims[j]);
                        out.push(Unit {
                            start: *t,
                            end: up_t,
                            action: Action::Key { keys: keys::key_name(*key), count: 1, interval_ms: 0, hold_ms: up_t.saturating_sub(*t) },
                        });
                        idx = j + 1;
                    }
                    Some(_) => {
                        open.insert(key.vk);
                        out.push(Unit { start: *t, end: *t, action: Action::KeyDown { keys: keys::key_name(*key) } });
                        idx += 1;
                    }
                    // Still held when recording stopped (usually the stop hotkey's modifier).
                    None => idx += 1,
                }
            }
            Prim::Up { t, key } => {
                if open.remove(&key.vk) {
                    out.push(Unit { start: *t, end: *t, action: Action::KeyUp { keys: keys::key_name(*key) } });
                }
                idx += 1;
            }
        }
    }
    out
}

/// Pass 3a: repeated clicks at one spot become one click with a count.
fn merge_clicks(units: Vec<Unit>) -> Vec<Unit> {
    let mut out: Vec<Unit> = Vec::with_capacity(units.len());
    // Start time of every click merged into the last unit, for the average interval.
    let mut starts: Vec<u32> = Vec::new();
    for u in units {
        if let (Some(prev), Action::Click { button: b2, at: at2, .. }) = (out.last_mut(), &u.action) {
            if let Action::Click { button: b1, at: at1, count, interval_ms, .. } = &mut prev.action {
                let close = match (*at1, *at2) {
                    (Some(a), Some(b)) => (a.x - b.x).abs() <= CLICK_SLOP_PX && (a.y - b.y).abs() <= CLICK_SLOP_PX,
                    (None, None) => true,
                    _ => false,
                };
                let last_start = *starts.last().unwrap_or(&prev.start);
                if *b1 == *b2 && close && u.start.saturating_sub(last_start) <= CLICK_MERGE_MS {
                    starts.push(u.start);
                    *count += 1;
                    let span = u.start - starts[0];
                    *interval_ms = round10(span / (*count - 1)).max(10);
                    prev.end = u.end;
                    continue;
                }
            }
        }
        starts = vec![u.start];
        out.push(u);
    }
    out
}

/// Pass 3c: the same key pressed again and again becomes one press with a count.
fn merge_key_repeats(units: Vec<Unit>) -> Vec<Unit> {
    let mut out: Vec<Unit> = Vec::with_capacity(units.len());
    let mut starts: Vec<u32> = Vec::new();
    for u in units {
        if let (Some(prev), Action::Key { keys: k2, count: 1, .. }) = (out.last_mut(), &u.action) {
            if let Action::Key { keys: k1, count, interval_ms, .. } = &mut prev.action {
                let last_start = *starts.last().unwrap_or(&prev.start);
                if k1 == k2 && u.start.saturating_sub(last_start) <= TYPING_MAX_GAP_MS {
                    starts.push(u.start);
                    *count += 1;
                    *interval_ms = round10((u.start - starts[0]) / (*count - 1)).max(10);
                    prev.end = u.end;
                    continue;
                }
            }
        }
        starts = vec![u.start];
        out.push(u);
    }
    out
}

/// Pass 3b: quick single-character presses become typed text.
fn merge_typing(units: Vec<Unit>, layout: &dyn Layout) -> Vec<Unit> {
    let typed_char = |u: &Unit| -> Option<char> {
        let Action::Key { keys: combo, hold_ms, .. } = &u.action else { return None };
        if *hold_ms > TYPING_MAX_HOLD_MS {
            return None;
        }
        let parsed = keys::parse_combo(combo).ok()?;
        let (shift, rest): (Vec<Key>, Vec<Key>) = parsed.into_iter().partition(|k| k.vk == 0xA0 || k.vk == 0xA1 || k.vk == 0x10);
        if rest.len() != 1 || shift.len() > 1 || keys::is_modifier(rest[0].vk) {
            return None;
        }
        let vk = rest[0].vk;
        let printable = vk == 0x20 || (0x30..=0x39).contains(&vk) || (0x41..=0x5A).contains(&vk) || (0xBA..=0xC0).contains(&vk) || (0xDB..=0xDE).contains(&vk);
        if !printable {
            return None;
        }
        layout.char_for(vk, !shift.is_empty()).filter(|c| !c.is_control())
    };

    let mut out: Vec<Unit> = Vec::with_capacity(units.len());
    let mut run: Vec<(Unit, char)> = Vec::new();
    let flush = |run: &mut Vec<(Unit, char)>, out: &mut Vec<Unit>| {
        // Only spaces, or one key over and over (Space spam, a fire key), is not text:
        // it reads better as "Press Space 12×".
        let blank = run.iter().all(|(_, c)| c.is_whitespace());
        let one_key = run.len() >= 3 && run.iter().all(|(_, c)| *c == run[0].1);
        if run.len() >= 2 && !blank && !one_key {
            let text: String = run.iter().map(|(_, c)| *c).collect();
            let start = run[0].0.start;
            let last = run[run.len() - 1].0.start;
            let delay = round10((last - start) / (run.len() as u32 - 1));
            out.push(Unit { start, end: run[run.len() - 1].0.end, action: Action::Type { text, delay_ms: delay } });
        } else {
            out.extend(run.iter().map(|(u, _)| u.clone()));
        }
        run.clear();
    };
    for u in units {
        match typed_char(&u) {
            Some(c) if run.last().map_or(true, |(prev, _)| u.start.saturating_sub(prev.start) <= TYPING_MAX_GAP_MS) => run.push((u, c)),
            Some(c) => {
                flush(&mut run, &mut out);
                run.push((u, c));
            }
            None => {
                flush(&mut run, &mut out);
                out.push(u);
            }
        }
    }
    flush(&mut run, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Us;
    impl Layout for Us {
        fn char_for(&self, vk: u16, shift: bool) -> Option<char> {
            let c = match vk {
                0x20 => ' ',
                0x30..=0x39 if shift => b")!@#$%^&*("[(vk - 0x30) as usize] as char,
                0x30..=0x39 => vk as u8 as char,
                0x41..=0x5A if shift => vk as u8 as char,
                0x41..=0x5A => (vk as u8 as char).to_ascii_lowercase(),
                0xBE => if shift { '>' } else { '.' },
                _ => return None,
            };
            Some(c)
        }
    }

    fn ids() -> impl FnMut() -> String {
        let mut n = 0;
        move || {
            n += 1;
            format!("s{n}")
        }
    }

    fn run(events: &[RawEvent]) -> Vec<Action> {
        run_with(events, Options::default())
    }

    fn run_with(events: &[RawEvent], opts: Options) -> Vec<Action> {
        to_steps(events, &opts, &Us, ids()).into_iter().map(|s| s.action).collect()
    }

    fn mv(t: u32, x: i32, y: i32) -> RawEvent {
        RawEvent::Move { t, x, y, dx: 0, dy: 0, hidden: false }
    }
    fn rel(t: u32, dx: i32, dy: i32) -> RawEvent {
        RawEvent::Move { t, x: 960, y: 540, dx, dy, hidden: true }
    }
    fn btn(t: u32, down: bool, x: i32, y: i32) -> RawEvent {
        RawEvent::Button { t, button: MouseButton::Left, down, x, y, hidden: false }
    }
    fn key(t: u32, name: &str, down: bool) -> RawEvent {
        let k = keys::parse_key(name).unwrap();
        RawEvent::Key { t, vk: k.vk, extended: k.extended, down }
    }
    fn tap(t: u32, name: &str) -> [RawEvent; 2] {
        [key(t, name, true), key(t + 40, name, false)]
    }

    #[test]
    fn a_still_press_is_a_click_at_its_position() {
        let a = run(&[btn(0, true, 100, 200), mv(30, 101, 201), btn(60, false, 101, 201)]);
        assert_eq!(
            a,
            vec![Action::Click { button: MouseButton::Left, count: 1, interval_ms: 0, hold_ms: 60, at: Some(Point { x: 100, y: 200 }), jitter_px: 0, jitter_ms: 0 }]
        );
    }

    #[test]
    fn quick_repeats_merge_into_one_counted_click() {
        let mut ev = Vec::new();
        for i in 0..15 {
            ev.push(btn(i * 50, true, 10, 10));
            ev.push(btn(i * 50 + 20, false, 10, 10));
        }
        let a = run(&ev);
        assert_eq!(a.len(), 1);
        let Action::Click { count, interval_ms, .. } = a[0] else { panic!("{a:?}") };
        assert_eq!((count, interval_ms), (15, 50));
    }

    #[test]
    fn click_wait_click_matches_the_users_example() {
        let mut ev = Vec::new();
        for i in 0..15 {
            ev.extend([btn(i * 100, true, 5, 5), btn(i * 100 + 10, false, 5, 5)]);
        }
        for i in 0..15 {
            ev.extend([btn(16_410 + i * 100, true, 5, 5), btn(16_410 + i * 100 + 10, false, 5, 5)]);
        }
        let a = run(&ev);
        assert!(matches!(a[0], Action::Click { count: 15, interval_ms: 100, .. }), "{a:?}");
        assert_eq!(a[1], Action::Wait { ms: 15_000, jitter_ms: 0 });
        assert!(matches!(a[2], Action::Click { count: 15, .. }));
    }

    #[test]
    fn press_move_release_is_a_drag_with_its_path() {
        let a = run(&[btn(0, true, 0, 0), mv(8, 20, 0), mv(16, 60, 5), mv(24, 100, 10), btn(40, false, 100, 10)]);
        let [Action::Drag { from, to, duration_ms, path, relative, .. }] = a.as_slice() else { panic!("{a:?}") };
        assert_eq!(*from, Some(Point { x: 0, y: 0 }));
        assert_eq!(*to, Point { x: 100, y: 10 });
        assert_eq!(*duration_ms, 40);
        assert!(!relative);
        assert_eq!(path.first(), Some(&Sample(0, 0, 0, 0, 0)));
        assert_eq!(path.last(), Some(&Sample(24, 100, 10, 0, 0)));
    }

    #[test]
    fn without_moves_a_drag_keeps_its_ends_and_drops_the_path() {
        let opts = Options { keep_moves: false, ..Options::default() };
        let a = run_with(&[mv(0, 5, 5), mv(10, 50, 50), btn(20, true, 0, 0), mv(28, 50, 0), btn(40, false, 100, 0)], opts);
        let [Action::Drag { path, to, .. }] = a.as_slice() else { panic!("{a:?}") };
        assert!(path.is_empty());
        assert_eq!(*to, Point { x: 100, y: 0 });
    }

    #[test]
    fn movement_between_actions_is_a_path() {
        let a = run(&[mv(0, 0, 0), mv(8, 30, 0), mv(16, 90, 0), btn(100, true, 90, 0), btn(120, false, 90, 0)]);
        assert!(matches!(&a[0], Action::Path { samples, relative: false } if samples.len() == 3));
        assert_eq!(a[1], Action::Wait { ms: 80, jitter_ms: 0 });
        assert!(matches!(a[2], Action::Click { .. }));
    }

    #[test]
    fn game_movement_is_relative_and_clicks_do_not_warp() {
        let a = run(&[
            rel(0, 4, 0),
            rel(8, 6, -1),
            rel(16, 9, -2),
            RawEvent::Button { t: 30, button: MouseButton::Left, down: true, x: 960, y: 540, hidden: true },
            RawEvent::Button { t: 50, button: MouseButton::Left, down: false, x: 960, y: 540, hidden: true },
            rel(60, 3, 3),
            rel(68, 3, 3),
        ]);
        assert!(matches!(&a[0], Action::Path { relative: true, samples } if samples[1].3 == 6), "{a:?}");
        assert!(matches!(a[1], Action::Click { at: None, .. }));
        // Trailing camera movement is kept in games.
        assert!(matches!(a.last(), Some(Action::Path { relative: true, .. })));
    }

    #[test]
    fn trailing_desktop_movement_is_dropped() {
        let a = run(&[btn(0, true, 5, 5), btn(20, false, 5, 5), mv(100, 300, 300), mv(108, 600, 10)]);
        assert_eq!(a.len(), 1);
    }

    #[test]
    fn combos_and_typing() {
        let mut ev = vec![key(0, "Ctrl", true)];
        ev.extend(tap(20, "S"));
        ev.push(key(100, "Ctrl", false));
        ev.push(key(400, "Shift", true));
        ev.extend(tap(410, "H"));
        ev.push(key(470, "Shift", false));
        ev.extend(tap(520, "I"));
        ev.extend(tap(640, "Space"));
        ev.extend(tap(760, "Period"));
        let a = run(&ev);
        assert_eq!(a[0], Action::Key { keys: "Ctrl+S".into(), count: 1, interval_ms: 0, hold_ms: 40 });
        assert!(matches!(a[1], Action::Wait { .. }));
        let Action::Type { text, .. } = &a[2] else { panic!("{a:?}") };
        assert_eq!(text, "Hi .");
    }

    #[test]
    fn space_spam_is_a_counted_press_not_blank_text() {
        let mut ev = Vec::new();
        for i in 0..12 {
            ev.extend(tap(i * 140, "Space"));
        }
        let a = run(&ev);
        assert_eq!(a, vec![Action::Key { keys: "Space".into(), count: 12, interval_ms: 140, hold_ms: 40 }]);
        // The same for one letter hammered in a game.
        let mut ev = Vec::new();
        for i in 0..5 {
            ev.extend(tap(i * 200, "E"));
        }
        assert!(matches!(&run(&ev)[..], [Action::Key { keys, count: 5, .. }] if keys == "E"));
        // Real words with doubled letters still become text.
        let mut ev = Vec::new();
        for (i, k) in ["H", "E", "L", "L", "O"].iter().enumerate() {
            ev.extend(tap(i as u32 * 120, k));
        }
        assert!(matches!(&run(&ev)[..], [Action::Type { text, .. }] if text == "hello"));
    }

    #[test]
    fn typing_merge_can_be_turned_off() {
        let mut ev = Vec::new();
        ev.extend(tap(0, "A"));
        ev.extend(tap(100, "B"));
        let a = run_with(&ev, Options { merge_typing: false, ..Options::default() });
        assert!(matches!(&a[0], Action::Key { keys, .. } if keys == "A"));
        assert!(matches!(&a[2], Action::Key { keys, .. } if keys == "B"));
    }

    #[test]
    fn a_key_held_across_clicks_becomes_down_and_up() {
        let a = run(&[key(0, "W", true), key(30, "W", true), btn(100, true, 1, 1), btn(120, false, 1, 1), key(2000, "W", false)]);
        assert_eq!(a[0], Action::KeyDown { keys: "W".into() });
        assert!(matches!(a[2], Action::Click { .. }));
        assert_eq!(a.last(), Some(&Action::KeyUp { keys: "W".into() }));
        assert_eq!(a.iter().filter(|x| matches!(x, Action::KeyDown { .. })).count(), 1, "auto-repeat is ignored");
    }

    #[test]
    fn ctrl_click_keeps_ctrl_held_around_the_click() {
        let a = run(&[key(0, "Ctrl", true), btn(50, true, 1, 1), btn(70, false, 1, 1), key(120, "Ctrl", false)]);
        assert_eq!(a[0], Action::KeyDown { keys: "Ctrl".into() });
        assert!(matches!(a[2], Action::Click { .. }));
        assert_eq!(a[4], Action::KeyUp { keys: "Ctrl".into() });
    }

    #[test]
    fn lone_modifier_taps_and_dangling_keys() {
        let a = run(&[key(0, "Ctrl", true), key(10, "Shift", true), key(60, "Shift", false), key(70, "Ctrl", false), key(500, "Alt", true)]);
        assert_eq!(a, vec![Action::Key { keys: "Ctrl+Shift".into(), count: 1, interval_ms: 0, hold_ms: 70 }]);
        // An up with no down (key held before recording) is ignored.
        assert!(run(&[key(0, "Ctrl", false)]).is_empty());
    }

    #[test]
    fn wheel_notches_accumulate_and_point_down_positive() {
        let w = |t, delta| RawEvent::Wheel { t, delta, horizontal: false, x: 10, y: 10 };
        let a = run(&[w(0, -120), w(30, -120), w(60, -120), w(600, 240)]);
        assert_eq!(a[0], Action::Scroll { dx: 0, dy: 3, at: Some(Point { x: 10, y: 10 }) });
        assert!(matches!(a[1], Action::Wait { .. }));
        assert_eq!(a[2], Action::Scroll { dx: 0, dy: -2, at: Some(Point { x: 10, y: 10 }) });
    }

    #[test]
    fn compact_waits_cap_long_pauses() {
        let ev = [btn(0, true, 0, 0), btn(10, false, 0, 0), btn(9000, true, 50, 50), btn(9010, false, 50, 50)];
        assert_eq!(run(&ev)[1], Action::Wait { ms: 8990, jitter_ms: 0 });
        assert_eq!(run_with(&ev, Options { keep_waits: false, ..Options::default() })[1], Action::Wait { ms: COMPACT_WAIT_MS, jitter_ms: 0 });
    }
}
