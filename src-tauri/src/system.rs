//! Window and process facts the engine and HUD need.

use std::mem::size_of;

use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, POINT};
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows::Win32::System::Threading::{OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::model::Point;

pub fn hwnd(raw: isize) -> HWND {
    HWND(raw as _)
}

/// Whether `p` is over the top-level window `root` (or one of its children).
pub fn point_on_window(p: Point, root: isize) -> bool {
    unsafe {
        let under = WindowFromPoint(POINT { x: p.x, y: p.y });
        !under.is_invalid() && GetAncestor(under, GA_ROOT) == hwnd(root)
    }
}

pub fn foreground_is(root: isize) -> bool {
    unsafe { GetForegroundWindow() == hwnd(root) }
}

/// Elevation of a process; `None` when Windows will not say, which for a normal
/// process looking at another usually means the other one runs at a higher level.
fn elevated(pid: u32) -> Option<bool> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut token = HANDLE::default();
        let opened = OpenProcessToken(process, TOKEN_QUERY, &mut token);
        let _ = CloseHandle(process);
        opened.ok()?;
        let mut info = TOKEN_ELEVATION::default();
        let mut len = 0u32;
        let ok = GetTokenInformation(token, TokenElevation, Some(&mut info as *mut _ as *mut _), size_of::<TOKEN_ELEVATION>() as u32, &mut len);
        let _ = CloseHandle(token);
        ok.ok()?;
        Some(info.TokenIsElevated != 0)
    }
}

/// Windows silently drops input sent from a normal app to an app running as
/// administrator. Say so instead of looking broken.
pub fn elevation_warning() -> Option<String> {
    if elevated(std::process::id()).unwrap_or(false) {
        return None;
    }
    let pid = unsafe {
        let fg = GetForegroundWindow();
        if fg.is_invalid() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(fg, Some(&mut pid));
        pid
    };
    if pid == 0 || pid == std::process::id() {
        return None;
    }
    match elevated(pid) {
        Some(true) => Some("The active app is running as administrator, so Windows will block Automata's input. Run Automata as administrator to control it.".into()),
        None => Some("The active app may be running as administrator. If nothing happens, run Automata as administrator.".into()),
        Some(false) => None,
    }
}
