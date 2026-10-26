//! The decision behind "Esc stops a running macro". Pure and free of OS types, so it is
//! tested without Windows; `os.rs` feeds it from the low-level keyboard hook.

/// Virtual-key code of Esc.
pub const VK_ESC: u16 = 0x1B;

/// Whether a key event from the low-level keyboard hook should stop the current run.
///
/// Only a physical Esc key-down counts, and only while a run is active. Injected events
/// are ignored, so an Esc pressed by a macro step (or by another tool) never stops the run
/// that sent it. The key itself is never consumed; that is the hook's job to honor.
pub fn is_stop_press(vk: u16, injected: bool, down: bool, run_active: bool) -> bool {
    run_active && down && !injected && vk == VK_ESC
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
    fn injected_esc_from_a_macro_step_is_ignored() {
        assert!(!is_stop_press(VK_ESC, true, true, true));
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
