//! What recording and the point picker take from the low-level hooks. Pure and free of OS
//! types, so it is tested without Windows; `os.rs` feeds it from the hook structs.

/// Whether input carrying this `dwExtraInfo` is the user's, as far as recording and picking
/// are concerned. The only input to ignore is what Automata sent itself, tagged with
/// `automata_tag`; everything else counts, including other tools' injected input. Remote
/// desktop sessions (RustDesk tags its events with 100) reach Windows as injected input, so
/// refusing all injected events would record and pick nothing over them.
pub fn is_user_input(extra_info: usize, automata_tag: usize) -> bool {
    extra_info != automata_tag
}

#[cfg(test)]
mod tests {
    use super::*;

    const TAG: usize = 0x4155_544F;
    const RUSTDESK: usize = 100;

    #[test]
    fn rustdesk_tagged_input_counts() {
        assert!(is_user_input(RUSTDESK, TAG));
    }

    #[test]
    fn untagged_injected_input_counts() {
        // On-screen keyboard, other remote tools, accessibility software: extra info 0.
        assert!(is_user_input(0, TAG));
    }

    #[test]
    fn automata_tagged_input_is_ignored() {
        assert!(!is_user_input(TAG, TAG));
    }
}
