//! The decision behind "Esc stops a running macro" and "Esc ends a recording". Pure and free
//! of OS types, so it is tested without Windows; `os.rs` feeds it from the low-level keyboard
//! hook.

/// Virtual-key code of Esc.
pub const VK_ESC: u16 = 0x1B;

/// Whether a key event from the low-level keyboard hook should stop the current run.
///
/// Only an Esc key-down counts, and only while a run is active. `from_automata` is true for
/// input Automata sent itself (tagged in `dwExtraInfo`), so an Esc pressed by a macro step
/// never stops the run that sent it. Other injected input, such as a remote-desktop session
/// or an on-screen keyboard, counts like a physical key. The key itself is never consumed;
/// that is the hook's job to honor.
pub fn is_stop_press(vk: u16, from_automata: bool, down: bool, run_active: bool) -> bool {
    run_active && down && !from_automata && vk == VK_ESC
}

/// Whether a key press is recorded as a step. Esc ends the recording, so neither its
/// key-down nor its key-up is a step.
pub fn records_key(vk: u16) -> bool {
    vk != VK_ESC
}

/// What an Esc press should stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    Run,
    Record,
}

/// What a key event from the low-level keyboard hook should stop, if anything. A run takes
/// precedence, though a run and a recording never overlap. `record_active` is true from the
/// start of a recording's countdown until it ends. Same rules as [`is_stop_press`]: Esc
/// key-down only, never Automata's own tagged input.
pub fn stop_target(vk: u16, from_automata: bool, down: bool, run_active: bool, record_active: bool) -> Option<Stop> {
    if !is_stop_press(vk, from_automata, down, run_active || record_active) {
        None
    } else if run_active {
        Some(Stop::Run)
    } else {
        Some(Stop::Record)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn esc_is_not_recorded_but_other_keys_are() {
        assert!(!records_key(VK_ESC));
        for vk in [0x78, 0x0D, 0x20, 0x41, 0x1C] {
            assert!(records_key(vk), "vk {vk:#x}");
        }
    }

    #[test]
    fn esc_down_ends_an_active_recording() {
        assert_eq!(stop_target(VK_ESC, false, true, false, true), Some(Stop::Record));
    }

    #[test]
    fn esc_down_stops_an_active_run() {
        assert_eq!(stop_target(VK_ESC, false, true, true, false), Some(Stop::Run));
    }

    #[test]
    fn esc_does_nothing_while_idle() {
        assert_eq!(stop_target(VK_ESC, false, true, false, false), None);
    }

    #[test]
    fn esc_up_and_automata_tagged_esc_do_not_end_a_recording() {
        assert_eq!(stop_target(VK_ESC, false, false, false, true), None);
        assert_eq!(stop_target(VK_ESC, true, true, false, true), None);
    }

    #[test]
    fn other_keys_including_the_record_hotkey_do_not_end_a_recording_here() {
        // F9 ends a recording through its own registered hotkey, not this watcher.
        for vk in [0x78, 0x75, 0x0D, 0x41] {
            assert_eq!(stop_target(vk, false, true, false, true), None, "vk {vk:#x}");
        }
    }

    #[test]
    fn physical_esc_down_during_a_run_stops_it() {
        assert!(is_stop_press(VK_ESC, false, true, true));
    }

    #[test]
    fn nothing_happens_without_an_active_run() {
        assert!(!is_stop_press(VK_ESC, false, true, false));
    }

    #[test]
    fn esc_sent_by_automata_itself_is_ignored() {
        assert!(!is_stop_press(VK_ESC, true, true, true));
    }

    #[test]
    fn esc_injected_by_another_tool_stops_the_run() {
        // Remote desktop or an on-screen keyboard: injected by the OS's flags, but not
        // tagged by Automata, so the caller passes from_automata = false.
        assert!(is_stop_press(VK_ESC, false, true, true));
    }

    #[test]
    fn key_up_does_not_stop_the_run() {
        assert!(!is_stop_press(VK_ESC, false, false, true));
    }

    #[test]
    fn other_keys_never_stop_the_run() {
        // F6 (run toggle), F7 (pause), Enter, Space and a letter.
        for vk in [0x75, 0x76, 0x0D, 0x20, 0x41] {
            assert!(!is_stop_press(vk, false, true, true), "vk {vk:#x}");
        }
    }
}
