//! The input thread: global hotkeys, recording and the on-screen point picker.
//!
//! Low-level hooks and hotkeys deliver to the thread that installed them, through its
//! message loop, so all of it lives on one dedicated thread. Other threads talk to it
//! through a command channel plus a wake-up `PostThreadMessageW`.
//!
//! Recording combines two sources:
//! * low-level hooks for buttons, wheel and keys (with positions; input tagged by Automata's
//!   own playback is never recorded, but other tools' injected input, such as a remote
//!   desktop session, is), and
//! * Raw Input for mouse motion, because in games the cursor is captured and only the raw
//!   device deltas carry the movement.

use std::cell::RefCell;
use std::mem::size_of;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use windows::core::w;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::capture;
use crate::coalesce::{Layout, RawEvent};
use crate::input;
use crate::keys;
use crate::stop_key;
use crate::model::{MouseButton, Point};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum HotkeyAction {
    RunToggle,
    Pause,
    RecordToggle,
    Macro { id: String },
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyStatus {
    pub action: HotkeyAction,
    pub keys: String,
    pub error: Option<String>,
}

pub enum OsEvent {
    Hotkey(HotkeyAction),
    PickMove(Point),
    Picked(Option<Point>),
    /// An Esc press while a run is active.
    StopRun,
    /// An Esc press while a recording (or its countdown) is active.
    StopRecord,
}

pub type OsEmit = Arc<dyn Fn(OsEvent) + Send + Sync>;

pub struct Recording {
    pub events: Vec<RawEvent>,
    pub duration_ms: u32,
    /// Keyboard layout of the window that had focus when recording started.
    pub layout: isize,
}

enum Command {
    Hotkeys(Vec<(HotkeyAction, String)>, mpsc::Sender<Vec<HotkeyStatus>>),
    StartRecording,
    StopRecording(mpsc::Sender<Recording>),
    StartPick,
    CancelPick,
    RunActive(bool),
    RecordActive(bool),
}

const WM_WAKE: u32 = WM_APP + 1;
const WM_PICK_DONE: u32 = WM_APP + 2;
/// Mouse samples are kept at most this often (125 Hz): smooth, and small on disk.
const SAMPLE_MS: u32 = 8;

pub struct InputThread {
    thread_id: u32,
    tx: mpsc::Sender<Command>,
    /// Events captured so far in the current recording, for the HUD.
    pub recorded: Arc<AtomicUsize>,
}

impl InputThread {
    pub fn spawn(emit: OsEmit) -> Result<Self, String> {
        let (tx, rx) = mpsc::channel::<Command>();
        let (ready_tx, ready_rx) = mpsc::channel::<u32>();
        let recorded = Arc::new(AtomicUsize::new(0));
        let count = recorded.clone();
        std::thread::Builder::new()
            .name("automata-input".into())
            .spawn(move || unsafe {
                // Create this thread's message queue before anyone posts to it.
                let mut msg = MSG::default();
                let _ = PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE);
                let module = GetModuleHandleW(None).ok().map(|m| HINSTANCE(m.0));
                // A never-shown window to receive Raw Input while other apps have focus.
                let raw_hwnd = CreateWindowExW(WS_EX_TOOLWINDOW, w!("STATIC"), w!("automata-raw-input"), WS_POPUP, 0, 0, 0, 0, None, None, module, None)
                    .unwrap_or_default();
                STATE.with(|s| {
                    *s.borrow_mut() = Some(State {
                        emit,
                        own_pid: std::process::id(),
                        module,
                        raw_hwnd,
                        hooks: None,
                        stop_hook: None,
                        run_active: false,
                        record_active: false,
                        timer: 0,
                        hotkeys: Vec::new(),
                        mode: Mode::Idle,
                        count,
                    })
                });
                let _ = ready_tx.send(GetCurrentThreadId());
                message_loop(rx);
            })
            .map_err(|e| e.to_string())?;
        let thread_id = ready_rx.recv_timeout(Duration::from_secs(5)).map_err(|_| "Input thread did not start".to_string())?;
        Ok(InputThread { thread_id, tx, recorded })
    }

    fn send(&self, cmd: Command) {
        let _ = self.tx.send(cmd);
        unsafe {
            let _ = PostThreadMessageW(self.thread_id, WM_WAKE, WPARAM(0), LPARAM(0));
        }
    }

    pub fn set_hotkeys(&self, list: Vec<(HotkeyAction, String)>) -> Vec<HotkeyStatus> {
        let (tx, rx) = mpsc::channel();
        self.send(Command::Hotkeys(list, tx));
        rx.recv_timeout(Duration::from_secs(2)).unwrap_or_default()
    }

    pub fn start_recording(&self) {
        self.recorded.store(0, Ordering::Relaxed);
        self.send(Command::StartRecording);
    }

    pub fn stop_recording(&self) -> Option<Recording> {
        let (tx, rx) = mpsc::channel();
        self.send(Command::StopRecording(tx));
        rx.recv_timeout(Duration::from_secs(2)).ok()
    }

    pub fn start_pick(&self) {
        self.send(Command::StartPick);
    }

    pub fn cancel_pick(&self) {
        self.send(Command::CancelPick);
    }

    /// Tell the input thread whether a run is active. While one is, Esc stops it.
    pub fn set_run_active(&self, on: bool) {
        self.send(Command::RunActive(on));
    }

    /// Tell the input thread whether a recording, or its countdown, is active. While one is,
    /// Esc ends it.
    pub fn set_record_active(&self, on: bool) {
        self.send(Command::RecordActive(on));
    }
}

struct Rec {
    start: Instant,
    events: Vec<RawEvent>,
    last_pos: Point,
    acc: (i32, i32),
    pending: bool,
    last_sample: Option<u32>,
    layout: isize,
}

impl Rec {
    fn t(&self) -> u32 {
        self.start.elapsed().as_millis() as u32
    }

    /// Emit the pending movement as one sample, at most every `SAMPLE_MS` unless forced
    /// (forced before a button or key so the movement lands before it in time).
    fn sample(&mut self, t: u32, force: bool) {
        if !self.pending {
            return;
        }
        if !force && self.last_sample.is_some_and(|last| t < last + SAMPLE_MS) {
            return;
        }
        self.events.push(RawEvent::Move {
            t,
            x: self.last_pos.x,
            y: self.last_pos.y,
            dx: self.acc.0,
            dy: self.acc.1,
            hidden: !input::cursor_visible(),
        });
        self.acc = (0, 0);
        self.pending = false;
        self.last_sample = Some(t);
    }
}

struct Pick {
    last_move: Option<Instant>,
    /// The button whose release must also be swallowed after a pick or cancel.
    swallow_up: Option<u32>,
}

enum Mode {
    Idle,
    Recording(Rec),
    Picking(Pick),
}

struct State {
    emit: OsEmit,
    own_pid: u32,
    module: Option<HINSTANCE>,
    raw_hwnd: HWND,
    hooks: Option<(HHOOK, HHOOK)>,
    /// Keyboard hook that watches for Esc; installed only while a run or a recording is active.
    stop_hook: Option<HHOOK>,
    run_active: bool,
    record_active: bool,
    timer: usize,
    hotkeys: Vec<(i32, HotkeyAction, u16)>,
    mode: Mode,
    count: Arc<AtomicUsize>,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    STATE.with(|s| s.try_borrow_mut().ok().and_then(|mut s| s.as_mut().map(f)))
}

fn window_pid(hwnd: HWND) -> u32 {
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    pid
}

impl State {
    fn point_is_own(&self, pt: POINT) -> bool {
        unsafe {
            let hwnd = WindowFromPoint(pt);
            !hwnd.is_invalid() && window_pid(GetAncestor(hwnd, GA_ROOT)) == self.own_pid
        }
    }

    fn focus_is_own(&self) -> bool {
        unsafe { window_pid(GetForegroundWindow()) == self.own_pid }
    }

    fn install_hooks(&mut self) {
        if self.hooks.is_some() {
            return;
        }
        unsafe {
            let mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), self.module, 0);
            let kb = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), self.module, 0);
            match (mouse, kb) {
                (Ok(m), Ok(k)) => self.hooks = Some((m, k)),
                (m, k) => {
                    if let Ok(m) = m {
                        let _ = UnhookWindowsHookEx(m);
                    }
                    if let Ok(k) = k {
                        let _ = UnhookWindowsHookEx(k);
                    }
                }
            }
        }
    }

    fn remove_hooks(&mut self) {
        if let Some((m, k)) = self.hooks.take() {
            unsafe {
                let _ = UnhookWindowsHookEx(m);
                let _ = UnhookWindowsHookEx(k);
            }
        }
    }

    /// The Esc watcher is a hook of its own, apart from the recording and picking hooks, so
    /// recording behaves exactly as before. It is installed only while a run or a recording
    /// (countdown included) is active, so nothing listens to every keystroke while idle.
    fn sync_stop_hook(&mut self) {
        if (self.run_active || self.record_active) && self.stop_hook.is_none() {
            self.stop_hook = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(stop_key_proc), self.module, 0) }.ok();
        } else if !self.run_active && !self.record_active && let Some(hook) = self.stop_hook.take() {
            unsafe {
                let _ = UnhookWindowsHookEx(hook);
            }
        }
    }

    fn set_run_active(&mut self, on: bool) {
        self.run_active = on;
        self.sync_stop_hook();
    }

    fn set_record_active(&mut self, on: bool) {
        self.record_active = on;
        self.sync_stop_hook();
    }

    /// Observes keys for the Esc watcher. It never consumes anything: the key always
    /// continues to the focused app.
    fn on_stop_key(&mut self, msg: u32, info: &KBDLLHOOKSTRUCT) {
        // Only Automata's own tagged input is ignored. Other injected input (remote desktop,
        // on-screen keyboard) is as good as a physical key press.
        let from_automata = info.dwExtraInfo == input::AUTOMATA_INPUT_TAG;
        let down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
        match stop_key::stop_target(info.vkCode as u16, from_automata, down, self.run_active, self.record_active) {
            Some(stop_key::Stop::Run) => (self.emit)(OsEvent::StopRun),
            Some(stop_key::Stop::Record) => (self.emit)(OsEvent::StopRecord),
            None => {}
        }
    }

    fn set_raw_input(&self, on: bool) {
        let device = RAWINPUTDEVICE {
            usUsagePage: 0x01, // generic desktop
            usUsage: 0x02,     // mouse
            dwFlags: if on { RIDEV_INPUTSINK } else { RIDEV_REMOVE },
            hwndTarget: if on { self.raw_hwnd } else { HWND::default() },
        };
        unsafe {
            let _ = RegisterRawInputDevices(&[device], size_of::<RAWINPUTDEVICE>() as u32);
        }
    }

    fn start_recording(&mut self) {
        self.end_pick(None);
        if matches!(self.mode, Mode::Recording(_)) {
            return;
        }
        let layout = unsafe {
            let fg = GetForegroundWindow();
            GetKeyboardLayout(GetWindowThreadProcessId(fg, None)).0 as isize
        };
        self.mode = Mode::Recording(Rec {
            start: Instant::now(),
            events: Vec::with_capacity(4096),
            last_pos: input::cursor_pos(),
            acc: (0, 0),
            pending: false,
            last_sample: None,
            layout,
        });
        self.count.store(0, Ordering::Relaxed);
        self.install_hooks();
        self.set_raw_input(true);
        // Flushes the last movement sample when the mouse comes to rest.
        self.timer = unsafe { SetTimer(None, 0, 16, None) };
    }

    fn stop_recording(&mut self) -> Recording {
        let rec = match std::mem::replace(&mut self.mode, Mode::Idle) {
            Mode::Recording(mut rec) => {
                let t = rec.t();
                rec.sample(t, true);
                Recording { duration_ms: t, events: rec.events, layout: rec.layout }
            }
            other => {
                self.mode = other;
                Recording { events: Vec::new(), duration_ms: 0, layout: 0 }
            }
        };
        self.set_raw_input(false);
        if self.timer != 0 {
            unsafe {
                let _ = KillTimer(None, self.timer);
            }
            self.timer = 0;
        }
        if !matches!(self.mode, Mode::Picking(_)) {
            self.remove_hooks();
        }
        rec
    }

    fn start_pick(&mut self) {
        if matches!(self.mode, Mode::Recording(_)) {
            return;
        }
        self.mode = Mode::Picking(Pick { last_move: None, swallow_up: None });
        self.install_hooks();
        (self.emit)(OsEvent::PickMove(input::cursor_pos()));
    }

    /// Finish picking. `result` is reported unless the pick already reported itself.
    fn end_pick(&mut self, result: Option<Option<Point>>) {
        if let Mode::Picking(_) = self.mode {
            self.mode = Mode::Idle;
            self.remove_hooks();
            if let Some(r) = result {
                (self.emit)(OsEvent::Picked(r));
            }
        }
    }

    fn on_mouse(&mut self, msg: u32, info: &MSLLHOOKSTRUCT) -> bool {
        let user = capture::is_user_input(info.dwExtraInfo, input::AUTOMATA_INPUT_TAG);
        let pt = Point { x: info.pt.x, y: info.pt.y };
        let own = |s: &State| s.point_is_own(info.pt);
        match &mut self.mode {
            Mode::Idle => false,
            Mode::Recording(_) if !user => false,
            Mode::Recording(_) => {
                if msg != WM_MOUSEMOVE && own(self) {
                    return false;
                }
                let Mode::Recording(rec) = &mut self.mode else { return false };
                let t = rec.t();
                let hidden = || !input::cursor_visible();
                let button = |b: MouseButton, down: bool, rec: &mut Rec| {
                    rec.sample(t, true);
                    rec.events.push(RawEvent::Button { t, button: b, down, x: pt.x, y: pt.y, hidden: hidden() });
                };
                let xbutton = if (info.mouseData >> 16) as u16 == XBUTTON2 { MouseButton::X2 } else { MouseButton::X1 };
                match msg {
                    WM_MOUSEMOVE => {
                        rec.last_pos = pt;
                        rec.pending = true;
                        rec.sample(t, false);
                    }
                    WM_LBUTTONDOWN => button(MouseButton::Left, true, rec),
                    WM_LBUTTONUP => button(MouseButton::Left, false, rec),
                    WM_RBUTTONDOWN => button(MouseButton::Right, true, rec),
                    WM_RBUTTONUP => button(MouseButton::Right, false, rec),
                    WM_MBUTTONDOWN => button(MouseButton::Middle, true, rec),
                    WM_MBUTTONUP => button(MouseButton::Middle, false, rec),
                    WM_XBUTTONDOWN => button(xbutton, true, rec),
                    WM_XBUTTONUP => button(xbutton, false, rec),
                    WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
                        rec.sample(t, true);
                        let delta = (info.mouseData >> 16) as u16 as i16 as i32;
                        rec.events.push(RawEvent::Wheel { t, delta, horizontal: msg == WM_MOUSEHWHEEL, x: pt.x, y: pt.y });
                    }
                    _ => {}
                }
                self.count.store(rec.events.len(), Ordering::Relaxed);
                false
            }
            Mode::Picking(pick) => {
                if !user {
                    return false;
                }
                match msg {
                    WM_MOUSEMOVE => {
                        if pick.last_move.is_none_or(|l| l.elapsed() >= Duration::from_millis(16)) {
                            pick.last_move = Some(Instant::now());
                            (self.emit)(OsEvent::PickMove(pt));
                        }
                        false
                    }
                    WM_LBUTTONDOWN | WM_RBUTTONDOWN => {
                        pick.swallow_up = Some(if msg == WM_LBUTTONDOWN { WM_LBUTTONUP } else { WM_RBUTTONUP });
                        let result = (msg == WM_LBUTTONDOWN).then_some(pt);
                        (self.emit)(OsEvent::Picked(result));
                        true
                    }
                    m if Some(m) == pick.swallow_up => {
                        unsafe {
                            let _ = PostThreadMessageW(GetCurrentThreadId(), WM_PICK_DONE, WPARAM(0), LPARAM(0));
                        }
                        true
                    }
                    // Everything else (wheel, middle button) is swallowed while picking.
                    _ => msg != WM_MOUSEMOVE,
                }
            }
        }
    }

    fn on_key(&mut self, msg: u32, info: &KBDLLHOOKSTRUCT) -> bool {
        let user = capture::is_user_input(info.dwExtraInfo, input::AUTOMATA_INPUT_TAG);
        let down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
        let vk = info.vkCode as u16;
        match &mut self.mode {
            Mode::Idle => false,
            Mode::Recording(_) if !user => false,
            Mode::Recording(_) => {
                if !stop_key::records_key(vk) || self.focus_is_own() || self.hotkeys.iter().any(|(_, _, hv)| *hv == vk) {
                    return false;
                }
                let Mode::Recording(rec) = &mut self.mode else { return false };
                let t = rec.t();
                rec.sample(t, true);
                rec.events.push(RawEvent::Key { t, vk, extended: info.flags.0 & LLKHF_EXTENDED.0 != 0, down });
                self.count.store(rec.events.len(), Ordering::Relaxed);
                false
            }
            Mode::Picking(_) => {
                if user && vk == VK_ESCAPE.0 {
                    if down {
                        (self.emit)(OsEvent::Picked(None));
                        unsafe {
                            let _ = PostThreadMessageW(GetCurrentThreadId(), WM_PICK_DONE, WPARAM(0), LPARAM(0));
                        }
                    }
                    return true;
                }
                false
            }
        }
    }

    fn on_raw_input(&mut self, lparam: LPARAM) {
        let Mode::Recording(rec) = &mut self.mode else { return };
        let mut raw = RAWINPUT::default();
        let mut size = size_of::<RAWINPUT>() as u32;
        let got = unsafe {
            GetRawInputData(HRAWINPUT(lparam.0 as _), RID_INPUT, Some(&mut raw as *mut _ as *mut _), &mut size, size_of::<RAWINPUTHEADER>() as u32)
        };
        if got == u32::MAX || raw.header.dwType != RIM_TYPEMOUSE.0 {
            return;
        }
        // Injected input (ours or another tool's) has no device handle.
        if raw.header.hDevice.0.is_null() {
            return;
        }
        let mouse = unsafe { raw.data.mouse };
        if mouse.usFlags.0 & MOUSE_MOVE_ABSOLUTE.0 != 0 || (mouse.lLastX == 0 && mouse.lLastY == 0) {
            return;
        }
        rec.acc.0 += mouse.lLastX;
        rec.acc.1 += mouse.lLastY;
        rec.pending = true;
        let t = rec.t();
        rec.sample(t, false);
        self.count.store(rec.events.len(), Ordering::Relaxed);
    }

    fn set_hotkeys(&mut self, list: Vec<(HotkeyAction, String)>) -> Vec<HotkeyStatus> {
        for (id, _, _) in self.hotkeys.drain(..) {
            unsafe {
                let _ = UnregisterHotKey(None, id);
            }
        }
        let mut statuses = Vec::with_capacity(list.len());
        let mut taken: Vec<(u32, u16)> = Vec::new();
        for (i, (action, combo)) in list.into_iter().enumerate() {
            let id = i as i32 + 1;
            let error = match parse_hotkey(&combo) {
                Err(e) => Some(e),
                Ok((mods, vk)) if taken.contains(&(mods.0, vk)) => Some(format!("{combo} is already assigned to another action in Automata")),
                Ok((mods, vk)) => match unsafe { taken.push((mods.0, vk)); RegisterHotKey(None, id, mods | MOD_NOREPEAT, vk as u32) } {
                    Ok(()) => {
                        self.hotkeys.push((id, action.clone(), vk));
                        None
                    }
                    Err(_) => Some(format!("{combo} is already used by another app")),
                },
            };
            statuses.push(HotkeyStatus { action, keys: combo, error });
        }
        statuses
    }

    fn handle(&mut self, cmd: Command) {
        match cmd {
            Command::Hotkeys(list, reply) => {
                let statuses = self.set_hotkeys(list);
                let _ = reply.send(statuses);
            }
            Command::StartRecording => self.start_recording(),
            Command::StopRecording(reply) => {
                let rec = self.stop_recording();
                let _ = reply.send(rec);
            }
            Command::StartPick => self.start_pick(),
            Command::CancelPick => self.end_pick(Some(None)),
            Command::RunActive(on) => self.set_run_active(on),
            Command::RecordActive(on) => self.set_record_active(on),
        }
    }
}

/// `Ctrl+F9` → (`MOD_CONTROL`, `VK_F9`). A hotkey is modifiers plus exactly one key.
fn parse_hotkey(combo: &str) -> Result<(HOT_KEY_MODIFIERS, u16), String> {
    let parsed = keys::parse_combo(combo)?;
    let mut mods = HOT_KEY_MODIFIERS(0);
    let mut main = None;
    for k in parsed {
        match k.vk {
            0x11 | 0xA2 | 0xA3 => mods |= MOD_CONTROL,
            0x12 | 0xA4 | 0xA5 => mods |= MOD_ALT,
            0x10 | 0xA0 | 0xA1 => mods |= MOD_SHIFT,
            0x5B | 0x5C => mods |= MOD_WIN,
            vk if main.is_none() => main = Some(vk),
            _ => return Err(format!("{combo} has more than one main key")),
        }
    }
    main.map(|vk| (mods, vk)).ok_or_else(|| format!("{combo} needs a key besides the modifiers"))
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let info = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
        if with_state(|s| s.on_mouse(wparam.0 as u32, info)).unwrap_or(false) {
            return LRESULT(1);
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        if with_state(|s| s.on_key(wparam.0 as u32, info)).unwrap_or(false) {
            return LRESULT(1);
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// The Esc watcher's hook procedure. It only observes: every event, Esc included, is passed
/// on, so the focused app still receives the key.
unsafe extern "system" fn stop_key_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        with_state(|s| s.on_stop_key(wparam.0 as u32, info));
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

unsafe fn message_loop(rx: mpsc::Receiver<Command>) {
    let mut msg = MSG::default();
    loop {
        let r = unsafe { GetMessageW(&mut msg, None, 0, 0) };
        if r.0 <= 0 {
            break;
        }
        match msg.message {
            WM_WAKE => {
                while let Ok(cmd) = rx.try_recv() {
                    with_state(|s| s.handle(cmd));
                }
            }
            WM_PICK_DONE => {
                with_state(|s| s.end_pick(None));
            }
            WM_HOTKEY => {
                let id = msg.wParam.0 as i32;
                with_state(|s| {
                    if let Some((_, action, _)) = s.hotkeys.iter().find(|(hid, _, _)| *hid == id) {
                        (s.emit)(OsEvent::Hotkey(action.clone()));
                    }
                });
            }
            WM_TIMER => {
                with_state(|s| {
                    if let Mode::Recording(rec) = &mut s.mode {
                        let t = rec.t();
                        rec.sample(t, false);
                    }
                });
            }
            WM_INPUT => {
                with_state(|s| s.on_raw_input(msg.lParam));
                unsafe {
                    DispatchMessageW(&msg);
                }
            }
            _ => unsafe {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            },
        }
    }
}

/// The user's keyboard layout, for turning recorded key presses back into text.
pub struct WinLayout(pub isize);

impl Layout for WinLayout {
    fn char_for(&self, vk: u16, shift: bool) -> Option<char> {
        let mut state = [0u8; 256];
        if shift {
            state[0x10] = 0x80;
            state[0xA0] = 0x80;
        }
        let mut buf = [0u16; 4];
        let scan = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) };
        let hkl = (self.0 != 0).then(|| HKL(self.0 as _));
        // Flag 4: do not change the keyboard state (no dead-key side effects).
        let n = unsafe { ToUnicodeEx(vk as u32, scan, &state, &mut buf, 4, hkl) };
        if n == 1 { char::from_u32(buf[0] as u32) } else { None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkeys_parse_into_modifiers_and_one_key() {
        assert_eq!(parse_hotkey("F6").unwrap(), (HOT_KEY_MODIFIERS(0), 0x75));
        let (mods, vk) = parse_hotkey("ctrl+shift+f9").unwrap();
        assert_eq!(mods, MOD_CONTROL | MOD_SHIFT);
        assert_eq!(vk, 0x78);
        assert!(parse_hotkey("ctrl+alt").is_err());
        assert!(parse_hotkey("a+b").is_err());
    }
}
