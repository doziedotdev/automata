//! The decision behind "Esc stops a running macro". Pure and free of OS types, so it is
//! tested without Windows; `os.rs` feeds it from the low-level keyboard hook.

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

#[cfg(test)]
mod tests {
    use super::*;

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
