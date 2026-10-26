//! Synthetic input through `SendInput`.
//!
//! Keys are sent as hardware scan codes (what games read through DirectInput and Raw
//! Input), mouse positions as absolute virtual-desktop coordinates, and game-style mouse
//! motion as raw relative deltas. Everything is in physical pixels: Tauri makes the
//! process per-monitor DPI aware, so `GetCursorPos`, hooks and `SendInput` agree.

use std::mem::size_of;

use windows::Win32::Foundation::POINT;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::keys::Key;
use crate::model::{MouseButton, Point};

/// Carried in `dwExtraInfo` of every input Automata sends ("AUTO"), so hooks can tell its
/// own synthetic input from other injected input such as remote-desktop keystrokes.
pub const AUTOMATA_INPUT_TAG: usize = 0x4155_544F;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

pub fn virtual_screen() -> Rect {
    unsafe {
        Rect {
            left: GetSystemMetrics(SM_XVIRTUALSCREEN),
            top: GetSystemMetrics(SM_YVIRTUALSCREEN),
            width: GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1),
            height: GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1),
        }
    }
}

pub fn cursor_pos() -> Point {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    Point { x: p.x, y: p.y }
}

/// Whether the cursor is currently drawn. Games hide (and usually capture) it.
pub fn cursor_visible() -> bool {
    let mut info = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..Default::default() };
    unsafe { GetCursorInfo(&mut info).is_ok() && (info.flags.0 & CURSOR_SHOWING.0) != 0 }
}

fn send(inputs: &[INPUT]) {
    unsafe {
        SendInput(inputs, size_of::<INPUT>() as i32);
    }
}

fn mouse(dx: i32, dy: i32, data: u32, flags: MOUSE_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT { dx, dy, mouseData: data, dwFlags: flags, time: 0, dwExtraInfo: AUTOMATA_INPUT_TAG },
        },
    }
}

/// Map a pixel to the 0..=65535 range `SendInput` uses for absolute moves, so that
/// Windows' own mapping (`norm * size / 65536`, rounded down) lands exactly on `pixel`.
pub fn normalize(pixel: i32, origin: i32, size: i32) -> i32 {
    let offset = (pixel - origin).clamp(0, size - 1) as i64;
    ((offset * 65536 + size as i64 - 1) / size as i64).min(65535) as i32
}

pub fn move_to(p: Point) {
    let vs = virtual_screen();
    let nx = normalize(p.x, vs.left, vs.width);
    let ny = normalize(p.y, vs.top, vs.height);
    send(&[mouse(nx, ny, 0, MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK)]);
    // Absolute mapping can be off by a pixel on some multi-monitor layouts; settle it.
    let now = cursor_pos();
    if now != p {
        unsafe {
            let _ = SetCursorPos(p.x, p.y);
        }
    }
}

/// Raw relative motion, as a mouse would report it. This is what games read.
pub fn move_by(dx: i32, dy: i32) {
    if dx != 0 || dy != 0 {
        send(&[mouse(dx, dy, 0, MOUSEEVENTF_MOVE)]);
    }
}

pub fn button(b: MouseButton, down: bool) {
    let (flags, data) = match (b, down) {
        (MouseButton::Left, true) => (MOUSEEVENTF_LEFTDOWN, 0),
        (MouseButton::Left, false) => (MOUSEEVENTF_LEFTUP, 0),
        (MouseButton::Right, true) => (MOUSEEVENTF_RIGHTDOWN, 0),
        (MouseButton::Right, false) => (MOUSEEVENTF_RIGHTUP, 0),
        (MouseButton::Middle, true) => (MOUSEEVENTF_MIDDLEDOWN, 0),
        (MouseButton::Middle, false) => (MOUSEEVENTF_MIDDLEUP, 0),
        (MouseButton::X1, true) => (MOUSEEVENTF_XDOWN, XBUTTON1 as u32),
        (MouseButton::X1, false) => (MOUSEEVENTF_XUP, XBUTTON1 as u32),
        (MouseButton::X2, true) => (MOUSEEVENTF_XDOWN, XBUTTON2 as u32),
        (MouseButton::X2, false) => (MOUSEEVENTF_XUP, XBUTTON2 as u32),
    };
    send(&[mouse(0, 0, data, flags)]);
}

/// Scroll by wheel notches; positive `dy` scrolls down, positive `dx` scrolls right.
pub fn wheel(dx: i32, dy: i32) {
    if dy != 0 {
        send(&[mouse(0, 0, (-dy * WHEEL_DELTA as i32) as u32, MOUSEEVENTF_WHEEL)]);
    }
    if dx != 0 {
        send(&[mouse(0, 0, (dx * WHEEL_DELTA as i32) as u32, MOUSEEVENTF_HWHEEL)]);
    }
}

fn keyboard(vk: u16, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT { wVk: VIRTUAL_KEY(vk), wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: AUTOMATA_INPUT_TAG },
        },
    }
}

/// Send a key as a hardware scan code when the layout has one, else as a virtual key.
pub fn key(k: Key, down: bool) {
    let mapped = unsafe { MapVirtualKeyW(k.vk as u32, MAPVK_VK_TO_VSC_EX) };
    let scan = (mapped & 0xFF) as u16;
    let extended = k.extended || (mapped & 0xFF00) == 0xE000;
    let mut flags = if down { KEYBD_EVENT_FLAGS(0) } else { KEYEVENTF_KEYUP };
    if extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    if scan != 0 {
        send(&[keyboard(k.vk, scan, flags | KEYEVENTF_SCANCODE)]);
    } else {
        send(&[keyboard(k.vk, 0, flags)]);
    }
}

/// How to produce a character on the current layout: the key plus the modifiers to hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CharKeys {
    pub key: Key,
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
}

pub fn char_keys(ch: char) -> Option<CharKeys> {
    match ch {
        '\n' => return Some(CharKeys { key: Key { vk: 0x0D, extended: false }, shift: false, ctrl: false, alt: false }),
        '\t' => return Some(CharKeys { key: Key { vk: 0x09, extended: false }, shift: false, ctrl: false, alt: false }),
        _ => {}
    }
    let mut buf = [0u16; 2];
    if ch.encode_utf16(&mut buf).len() != 1 {
        return None;
    }
    let r = unsafe { VkKeyScanW(buf[0]) };
    if r == -1 {
        return None;
    }
    let vk = (r & 0xFF) as u16;
    let state = (r >> 8) & 0xFF;
    Some(CharKeys {
        key: Key { vk, extended: false },
        shift: state & 1 != 0,
        ctrl: state & 2 != 0,
        alt: state & 4 != 0,
    })
}

/// Type a character the layout cannot produce with a key press.
pub fn unicode(ch: char) {
    let mut buf = [0u16; 2];
    for unit in ch.encode_utf16(&mut buf).iter() {
        send(&[
            keyboard(0, *unit, KEYEVENTF_UNICODE),
            keyboard(0, *unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP),
        ]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Windows maps an absolute coordinate back to a pixel as `norm * size >> 16`.
    fn windows_maps_back(norm: i32, origin: i32, size: i32) -> i32 {
        origin + ((norm as i64 * size as i64) >> 16) as i32
    }

    #[test]
    fn normalize_lands_on_every_pixel() {
        for &(origin, size) in &[(0, 1920), (0, 2560), (-1920, 4480), (0, 3840), (-2560, 7680), (0, 1366)] {
            for pixel in origin..origin + size {
                let norm = normalize(pixel, origin, size);
                assert!((0..=65535).contains(&norm));
                assert_eq!(windows_maps_back(norm, origin, size), pixel, "origin {origin} size {size}");
            }
        }
    }

    /// Moves the real cursor, so it only runs when asked: `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn live_absolute_moves_land_on_the_exact_pixel() {
        let home = cursor_pos();
        let vs = virtual_screen();
        let points = [
            Point { x: vs.left + 1, y: vs.top + 1 },
            Point { x: vs.left + vs.width / 3, y: vs.top + vs.height / 2 },
            Point { x: vs.left + vs.width - 2, y: vs.top + vs.height - 2 },
            Point { x: vs.left + 1234, y: vs.top + 567 },
        ];
        let mut misses = Vec::new();
        for p in points {
            let vs = virtual_screen();
            let nx = normalize(p.x, vs.left, vs.width);
            let ny = normalize(p.y, vs.top, vs.height);
            // Absolute SendInput alone, without the SetCursorPos safety net in move_to.
            send(&[mouse(nx, ny, 0, MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK)]);
            std::thread::sleep(std::time::Duration::from_millis(30));
            let got = cursor_pos();
            if got != p {
                misses.push((p, got));
            }
        }
        move_to(home);
        assert!(misses.is_empty(), "absolute moves missed: {misses:?} on {vs:?}");
    }

    #[test]
    fn normalize_clamps_off_screen_points() {
        assert_eq!(normalize(-50, 0, 1920), 0);
        assert_eq!(windows_maps_back(normalize(5000, 0, 1920), 0, 1920), 1919);
    }
}
