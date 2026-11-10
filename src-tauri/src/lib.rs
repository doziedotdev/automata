mod capture;
mod chain;
mod coalesce;
mod engine;
mod input;
mod keys;
mod model;
mod motion;
mod os;
mod stop_key;
mod store;
mod system;
mod timing;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

use engine::{Engine, EngineEvent, Guard, SystemInput};
use model::{new_id, Macro, Step};
use os::{HotkeyAction, HotkeyStatus, InputThread, OsEvent, Recording, WinLayout};
use store::{Settings, Store};

enum RecordPhase {
    Idle,
    Countdown(Arc<AtomicBool>),
    Recording,
}

struct App {
    engine: Engine,
    input: InputThread,
    store: Store,
    settings: Mutex<Settings>,
    macros: Mutex<HashMap<String, Macro>>,
    /// The macro open in the editor; the global run hotkey runs it.
    active: Mutex<Option<String>>,
    recording: Mutex<RecordPhase>,
    last_recording: Mutex<Option<Recording>>,
    hotkeys: Mutex<Vec<HotkeyStatus>>,
    /// The macro of the current (or last) run, as it was when started, for the HUD.
    started: Mutex<Option<Macro>>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Notice {
    kind: &'static str,
    message: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct RecordState {
    phase: &'static str,
    countdown_ms: u32,
    elapsed_ms: u64,
    events: usize,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct RecordingSummary {
    duration_ms: u32,
    events: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Bootstrap {
    macros: Vec<Macro>,
    broken: Vec<String>,
    settings: Settings,
    hotkeys: Vec<HotkeyStatus>,
    version: String,
    screen: input::Rect,
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn notice(h: &AppHandle, kind: &'static str, message: impl Into<String>) {
    let _ = h.emit("notice", Notice { kind, message: message.into() });
}

// ---------------------------------------------------------------------------------------
// Windows: the main window and the HUD.

const HUD_WIDTH: f64 = 380.0;
const HUD_HEIGHT: f64 = 76.0;

fn main_window(h: &AppHandle) -> Option<WebviewWindow> {
    h.get_webview_window("main")
}

fn raw_hwnd(w: &WebviewWindow) -> Option<isize> {
    w.hwnd().ok().map(|h| h.0 as isize)
}

fn hud_window(h: &AppHandle) -> Option<WebviewWindow> {
    if let Some(w) = h.get_webview_window("hud") {
        return Some(w);
    }
    let w = WebviewWindowBuilder::new(h, "hud", WebviewUrl::App("hud".into()))
        .title("Automata")
        .inner_size(HUD_WIDTH, HUD_HEIGHT)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .visible(false)
        .build()
        .ok()?;
    // The HUD must never take focus from the game or app being automated.
    if let Some(hwnd) = raw_hwnd(&w) {
        use windows::Win32::UI::WindowsAndMessaging::*;
        unsafe {
            let hwnd = system::hwnd(hwnd);
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | WS_EX_NOACTIVATE.0 as isize | WS_EX_TOOLWINDOW.0 as isize);
        }
    }
    Some(w)
}

/// Show the HUD at the top centre of the monitor under the cursor, without activating it.
/// `interactive` makes it clickable (recording: its Stop button); otherwise clicks pass
/// through it so it never intercepts a macro's clicks.
fn show_hud(h: &AppHandle, interactive: bool) {
    let Some(w) = hud_window(h) else { return };
    let cursor = input::cursor_pos();
    if let Ok(monitors) = w.available_monitors() {
        let monitor = monitors.iter().find(|m| {
            let (p, s) = (m.position(), m.size());
            cursor.x >= p.x && cursor.x < p.x + s.width as i32 && cursor.y >= p.y && cursor.y < p.y + s.height as i32
        });
        if let Some(m) = monitor.or(monitors.first()) {
            let scale = m.scale_factor();
            let x = m.position().x + ((m.size().width as f64 - HUD_WIDTH * scale) / 2.0) as i32;
            let y = m.position().y + (20.0 * scale) as i32;
            let _ = w.set_position(PhysicalPosition::new(x, y));
        }
    }
    let _ = w.set_ignore_cursor_events(!interactive);
    if let Some(hwnd) = raw_hwnd(&w) {
        use windows::Win32::UI::WindowsAndMessaging::*;
        unsafe {
            let hwnd = system::hwnd(hwnd);
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE);
        }
    }
}

fn hide_hud(h: &AppHandle) {
    if let Some(w) = h.get_webview_window("hud") {
        let _ = w.hide();
    }
}

fn restore_main(h: &AppHandle) {
    if let Some(w) = main_window(h) {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

// ---------------------------------------------------------------------------------------
// Hotkeys

fn refresh_hotkeys(h: &AppHandle) -> Vec<HotkeyStatus> {
    let app = h.state::<App>();
    let s = app.settings.lock().unwrap().clone();
    let mut list = vec![(HotkeyAction::RunToggle, s.run_hotkey), (HotkeyAction::Pause, s.pause_hotkey), (HotkeyAction::RecordToggle, s.record_hotkey)];
    {
        let macros = app.macros.lock().unwrap();
        let mut with_keys: Vec<&Macro> = macros.values().filter(|m| m.hotkey.as_deref().is_some_and(|k| !k.trim().is_empty())).collect();
        with_keys.sort_by_key(|m| m.created);
        for m in with_keys {
            list.push((HotkeyAction::Macro { id: m.id.clone() }, m.hotkey.clone().unwrap_or_default()));
        }
    }
    list.retain(|(_, k)| !k.trim().is_empty());
    let statuses = app.input.set_hotkeys(list);
    *app.hotkeys.lock().unwrap() = statuses.clone();
    let _ = h.emit("hotkeys", statuses.clone());
    statuses
}

fn on_hotkey(h: &AppHandle, action: HotkeyAction) {
    let app = h.state::<App>();
    match action {
        HotkeyAction::RunToggle => {
            if app.engine.running_macro().is_some() {
                app.engine.stop();
            } else if !matches!(*app.recording.lock().unwrap(), RecordPhase::Idle) {
                end_recording(h);
            } else {
                let id = app.active.lock().unwrap().clone();
                let m = id.and_then(|id| app.macros.lock().unwrap().get(&id).cloned());
                match m {
                    Some(m) => start_run(h, m, 0),
                    None => notice(h, "info", "Open a macro in Automata first, then press the run hotkey."),
                }
            }
        }
        HotkeyAction::Pause => {
            let _ = app.engine.toggle_pause();
        }
        HotkeyAction::RecordToggle => {
            if matches!(*app.recording.lock().unwrap(), RecordPhase::Idle) {
                if let Err(e) = begin_recording(h, 0) {
                    notice(h, "error", e);
                }
            } else {
                end_recording(h);
            }
        }
        HotkeyAction::Macro { id } => {
            if app.engine.running_macro().is_some() {
                app.engine.stop();
            } else {
                // Release the library lock before start_run resolves the macro's callees.
                let m = app.macros.lock().unwrap().get(&id).cloned();
                if let Some(m) = m {
                    start_run(h, m, 0);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// Runs

/// Every macro `m` runs, checked against the saved library (`m` itself as given).
fn callees(app: &App, m: &Macro) -> Result<Vec<Macro>, String> {
    let cache = app.macros.lock().unwrap();
    chain::resolve(m, |id| cache.get(id).cloned())
}

fn start_run(h: &AppHandle, m: Macro, countdown_ms: u32) {
    let app = h.state::<App>();
    if !matches!(*app.recording.lock().unwrap(), RecordPhase::Idle) {
        notice(h, "error", "Stop recording before running a macro.");
        return;
    }
    let library = match callees(&app, &m) {
        Ok(found) => found.into_iter().map(|c| (c.id.clone(), c)).collect(),
        Err(e) => return notice(h, "error", e),
    };
    if app.engine.running_macro().is_none() {
        *app.started.lock().unwrap() = Some(m.clone());
    }
    if let Err(e) = app.engine.start(m, library, countdown_ms) {
        notice(h, "error", e);
    }
}

// ---------------------------------------------------------------------------------------
// Recording

fn begin_recording(h: &AppHandle, countdown_ms: u32) -> Result<(), String> {
    let app = h.state::<App>();
    if app.engine.running_macro().is_some() {
        return Err("Stop the running macro before recording.".into());
    }
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut phase = app.recording.lock().unwrap();
        if !matches!(*phase, RecordPhase::Idle) {
            return Err("Already recording.".into());
        }
        *phase = if countdown_ms > 0 { RecordPhase::Countdown(cancel.clone()) } else { RecordPhase::Recording };
    }
    if app.settings.lock().unwrap().minimize_while_recording {
        if let Some(w) = main_window(h) {
            let _ = w.minimize();
        }
    }
    app.input.set_record_active(true);
    show_hud(h, true);

    let h = h.clone();
    std::thread::spawn(move || {
        let app = h.state::<App>();
        if countdown_ms > 0 {
            let end = Instant::now() + Duration::from_millis(countdown_ms as u64);
            while Instant::now() < end {
                if cancel.load(Ordering::Relaxed) {
                    return;
                }
                let left = (end - Instant::now()).as_millis() as u32;
                let _ = h.emit("record:state", RecordState { phase: "countdown", countdown_ms: left, elapsed_ms: 0, events: 0 });
                std::thread::sleep(Duration::from_millis(50));
            }
            let mut phase = app.recording.lock().unwrap();
            if !matches!(*phase, RecordPhase::Countdown(_)) {
                return;
            }
            *phase = RecordPhase::Recording;
        }
        app.input.start_recording();
        let started = Instant::now();
        while matches!(*app.recording.lock().unwrap(), RecordPhase::Recording) {
            let _ = h.emit(
                "record:state",
                RecordState { phase: "recording", countdown_ms: 0, elapsed_ms: started.elapsed().as_millis() as u64, events: app.input.recorded.load(Ordering::Relaxed) },
            );
            std::thread::sleep(Duration::from_millis(100));
        }
    });
    Ok(())
}

fn end_recording(h: &AppHandle) {
    let app = h.state::<App>();
    let phase = std::mem::replace(&mut *app.recording.lock().unwrap(), RecordPhase::Idle);
    let summary = match phase {
        RecordPhase::Idle => return,
        RecordPhase::Countdown(cancel) => {
            cancel.store(true, Ordering::Relaxed);
            None
        }
        RecordPhase::Recording => app.input.stop_recording().map(|rec| {
            let summary = RecordingSummary { duration_ms: rec.duration_ms, events: rec.events.len() };
            *app.last_recording.lock().unwrap() = Some(rec);
            summary
        }),
    };
    app.input.set_record_active(false);
    hide_hud(h);
    restore_main(h);
    let _ = h.emit("record:state", RecordState { phase: "idle", countdown_ms: 0, elapsed_ms: 0, events: 0 });
    if let Some(s) = summary {
        let _ = h.emit("record:stopped", s);
    }
}

// ---------------------------------------------------------------------------------------
// Commands

#[tauri::command]
fn bootstrap(app: State<App>) -> Bootstrap {
    let report = app.store.load_macros();
    {
        let mut cache = app.macros.lock().unwrap();
        cache.clear();
        for m in &report.macros {
            cache.insert(m.id.clone(), m.clone());
        }
    }
    Bootstrap {
        macros: report.macros,
        broken: report.broken,
        settings: app.settings.lock().unwrap().clone(),
        hotkeys: app.hotkeys.lock().unwrap().clone(),
        version: env!("CARGO_PKG_VERSION").into(),
        screen: input::virtual_screen(),
    }
}

#[tauri::command]
async fn save_macro(h: AppHandle, m: Macro) -> Result<(), String> {
    let app = h.state::<App>();
    let mut m = m;
    m.hotkey = match m.hotkey.as_deref().map(str::trim) {
        Some("") | None => None,
        Some(k) => Some(keys::canonical_combo(k)?),
    };
    callees(&app, &m)?;
    app.store.save_macro(&m)?;
    let hotkey_changed = {
        let mut cache = app.macros.lock().unwrap();
        let before = cache.get(&m.id).and_then(|old| old.hotkey.clone());
        let changed = before != m.hotkey;
        cache.insert(m.id.clone(), m);
        changed
    };
    if hotkey_changed {
        refresh_hotkeys(&h);
    }
    Ok(())
}

#[tauri::command]
async fn delete_macro(h: AppHandle, id: String) -> Result<(), String> {
    let app = h.state::<App>();
    {
        let cache = app.macros.lock().unwrap();
        if let Some(err) = cache.get(&id).and_then(|m| chain::delete_blocked(&id, &m.name, cache.values())) {
            return Err(err);
        }
    }
    app.store.delete_macro(&id)?;
    let had_hotkey = app.macros.lock().unwrap().remove(&id).is_some_and(|m| m.hotkey.is_some());
    if had_hotkey {
        refresh_hotkeys(&h);
    }
    Ok(())
}

#[tauri::command]
fn set_active_macro(app: State<App>, id: Option<String>) {
    *app.active.lock().unwrap() = id;
}

#[tauri::command]
fn run_macro(h: AppHandle, m: Macro, countdown: bool) {
    let secs = h.state::<App>().settings.lock().unwrap().countdown_secs;
    start_run(&h, m, if countdown { secs * 1000 } else { 0 });
}

#[tauri::command]
fn stop_run(app: State<App>) {
    app.engine.stop();
}

#[tauri::command]
fn toggle_pause(app: State<App>) -> Option<bool> {
    app.engine.toggle_pause()
}

#[tauri::command]
fn start_recording(h: AppHandle, countdown: bool) -> Result<(), String> {
    let secs = h.state::<App>().settings.lock().unwrap().countdown_secs;
    begin_recording(&h, if countdown { secs * 1000 } else { 0 })
}

#[tauri::command]
async fn stop_recording(h: AppHandle) -> Result<(), String> {
    end_recording(&h);
    Ok(())
}

#[tauri::command]
async fn recording_steps(h: AppHandle, options: coalesce::Options) -> Result<Vec<Step>, String> {
    let app = h.state::<App>();
    {
        let mut s = app.settings.lock().unwrap();
        s.record_keep_moves = options.keep_moves;
        s.record_keep_waits = options.keep_waits;
        s.record_merge_typing = options.merge_typing;
        let _ = app.store.save_settings(&s);
    }
    let rec = app.last_recording.lock().unwrap();
    let rec = rec.as_ref().ok_or("There is no recording to insert.")?;
    Ok(coalesce::to_steps(&rec.events, &options, &WinLayout(rec.layout), new_id))
}

#[tauri::command]
fn discard_recording(app: State<App>) {
    *app.last_recording.lock().unwrap() = None;
}

#[tauri::command]
fn start_pick(h: AppHandle) -> Result<(), String> {
    let app = h.state::<App>();
    if app.engine.running_macro().is_some() || !matches!(*app.recording.lock().unwrap(), RecordPhase::Idle) {
        return Err("Finish the current run or recording first.".into());
    }
    if let Some(w) = main_window(&h) {
        let _ = w.minimize();
    }
    show_hud(&h, false);
    app.input.start_pick();
    Ok(())
}

#[tauri::command]
fn cancel_pick(app: State<App>) {
    app.input.cancel_pick();
}

#[tauri::command]
async fn save_settings(h: AppHandle, settings: Settings) -> Result<Vec<HotkeyStatus>, String> {
    let app = h.state::<App>();
    let mut settings = settings;
    for k in [&mut settings.run_hotkey, &mut settings.pause_hotkey, &mut settings.record_hotkey] {
        if !k.trim().is_empty() {
            *k = keys::canonical_combo(k)?;
        }
    }
    app.store.save_settings(&settings)?;
    let hotkeys_changed = {
        let mut s = app.settings.lock().unwrap();
        let changed = (&s.run_hotkey, &s.pause_hotkey, &s.record_hotkey) != (&settings.run_hotkey, &settings.pause_hotkey, &settings.record_hotkey);
        *s = settings;
        changed
    };
    Ok(if hotkeys_changed { refresh_hotkeys(&h) } else { app.hotkeys.lock().unwrap().clone() })
}

/// Exports the macro with every macro it runs, as last saved, so the file works on
/// another PC.
#[tauri::command]
async fn export_macro(h: AppHandle, path: String, m: Macro) -> Result<(), String> {
    let found = callees(&h.state::<App>(), &m)?;
    store::export_macro(std::path::Path::new(&path), &m, found)
}

/// Imports a shared macro and the macros it runs; the shared one comes first. Names that
/// clash with the library get a number, as new macros do.
#[tauri::command]
async fn import_macro(h: AppHandle, path: String) -> Result<Vec<Macro>, String> {
    let mut imported = store::import_macros(std::path::Path::new(&path), now_ms())?;
    let app = h.state::<App>();
    let mut taken: Vec<String> = app.macros.lock().unwrap().values().map(|m| m.name.trim().to_lowercase()).collect();
    for m in &mut imported {
        m.name = unique_name(m.name.trim(), &taken);
        taken.push(m.name.to_lowercase());
    }
    app.store.save_new_macros(&imported)?;
    app.macros.lock().unwrap().extend(imported.iter().map(|m| (m.id.clone(), m.clone())));
    Ok(imported)
}

/// `base`, or `base 2`, `base 3`… whichever is free, ignoring case (the editor's rule).
fn unique_name(base: &str, taken: &[String]) -> String {
    let free = |n: &str| !taken.iter().any(|t| t == &n.to_lowercase());
    if free(base) {
        return base.to_string();
    }
    (2..).map(|i| format!("{base} {i}")).find(|n| free(n)).unwrap_or_default()
}

#[tauri::command]
fn canonical_keys(keys: String) -> Result<String, String> {
    keys::canonical_combo(&keys)
}

/// Release anything a running macro is holding, end any recording, and exit.
fn shutdown(h: &AppHandle) {
    let app = h.state::<App>();
    app.engine.stop();
    for _ in 0..30 {
        if app.engine.running_macro().is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    end_recording(h);
    h.exit(0);
}

#[tauri::command]
fn quit(h: AppHandle) {
    shutdown(&h);
}

#[tauri::command]
fn started_macro(app: State<App>) -> Option<Macro> {
    app.started.lock().unwrap().clone()
}

#[tauri::command]
fn hud_state(app: State<App>) -> serde_json::Value {
    let recording = !matches!(*app.recording.lock().unwrap(), RecordPhase::Idle);
    serde_json::json!({
        "running": app.engine.running_macro().is_some(),
        "recording": recording,
        "hotkeys": app.hotkeys.lock().unwrap().clone(),
    })
}

// ---------------------------------------------------------------------------------------

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let h = app.handle().clone();
    let data_dir = app.path().app_data_dir()?;
    let store = Store::new(data_dir);
    let settings = store.load_settings();
    let main_hwnd = main_window(&h).and_then(|w| raw_hwnd(&w)).unwrap_or(0);

    let guard = Guard {
        point_is_self: Box::new(move |p| main_hwnd != 0 && system::point_on_window(p, main_hwnd)),
        focus_is_self: Box::new(move || main_hwnd != 0 && system::foreground_is(main_hwnd)),
        target_warning: Box::new(system::elevation_warning),
    };
    let eh = h.clone();
    let engine = Engine::new(
        Arc::new(SystemInput),
        guard,
        Arc::new(move |ev| match ev {
            EngineEvent::Started(p) => {
                eh.state::<App>().input.set_run_active(true);
                if eh.state::<App>().settings.lock().unwrap().show_hud {
                    show_hud(&eh, false);
                }
                let _ = eh.emit("run:started", p);
            }
            EngineEvent::Progress(p) => {
                let _ = eh.emit("run:progress", p);
            }
            EngineEvent::Ended(end) => {
                eh.state::<App>().input.set_run_active(false);
                hide_hud(&eh);
                let _ = eh.emit("run:ended", end);
            }
        }),
    );

    let oh = h.clone();
    let input = InputThread::spawn(Arc::new(move |ev| match ev {
        OsEvent::Hotkey(action) => {
            // Hotkeys can block briefly (stopping a recording); keep the input thread free.
            let hh = oh.clone();
            std::thread::spawn(move || on_hotkey(&hh, action));
        }
        OsEvent::StopRun => {
            // Off the hook's thread; stopping only flips the run's cancel flag.
            let hh = oh.clone();
            std::thread::spawn(move || hh.state::<App>().engine.stop());
        }
        OsEvent::StopRecord => {
            // Same path as the record hotkey. Stopping waits on the input thread, so it runs
            // off the hook's thread.
            let hh = oh.clone();
            std::thread::spawn(move || end_recording(&hh));
        }
        OsEvent::PickMove(p) => {
            let _ = oh.emit("pick:move", p);
        }
        OsEvent::Picked(p) => {
            hide_hud(&oh);
            restore_main(&oh);
            let _ = oh.emit("pick:done", p);
        }
    }))?;

    app.manage(App {
        engine,
        input,
        store,
        settings: Mutex::new(settings),
        macros: Mutex::new(HashMap::new()),
        active: Mutex::new(None),
        recording: Mutex::new(RecordPhase::Idle),
        last_recording: Mutex::new(None),
        hotkeys: Mutex::new(Vec::new()),
        started: Mutex::new(None),
    });

    // Load the library now so per-macro hotkeys work before the UI asks for it.
    {
        let app = h.state::<App>();
        let report = app.store.load_macros();
        let mut cache = app.macros.lock().unwrap();
        for m in report.macros {
            cache.insert(m.id.clone(), m);
        }
    }
    refresh_hotkeys(&h);
    // Create the HUD up front so it appears instantly when a run starts.
    let _ = hud_window(&h);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| restore_main(app)))
        .plugin(tauri_plugin_window_state::Builder::new().with_denylist(&["hud"]).build())
        .plugin(tauri_plugin_dialog::init())
        .setup(setup)
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    // Let the editor save pending changes first; it calls `quit` when done.
                    // If it doesn't answer in time, quit anyway.
                    api.prevent_close();
                    let h = window.app_handle().clone();
                    let _ = h.emit("app:closing", ());
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_secs(3));
                        shutdown(&h);
                    });
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            bootstrap,
            save_macro,
            delete_macro,
            set_active_macro,
            run_macro,
            stop_run,
            toggle_pause,
            start_recording,
            stop_recording,
            recording_steps,
            discard_recording,
            start_pick,
            cancel_pick,
            save_settings,
            export_macro,
            import_macro,
            canonical_keys,
            started_macro,
            hud_state,
            quit,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
