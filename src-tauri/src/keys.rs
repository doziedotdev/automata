//! Key names, combos and their Windows virtual-key codes.
//!
//! Names are what users read and type (`Ctrl+Shift+S`, `F6`, `NumEnter`), so they are
//! short, case-insensitive on input and canonical on output. The table is pure data;
//! scan codes are resolved against the live keyboard layout in `input.rs`.

/// A key Windows can send: a virtual-key code plus the extended-key bit that tells
/// apart pairs like Enter / NumEnter that share a virtual-key code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Key {
    pub vk: u16,
    pub extended: bool,
}

const fn k(vk: u16) -> Key {
    Key { vk, extended: false }
}
const fn kx(vk: u16) -> Key {
    Key { vk, extended: true }
}

/// Canonical name first; later entries with the same key are accepted aliases.
const NAMED: &[(&str, Key)] = &[
    ("Ctrl", k(0xA2)),
    ("Shift", k(0xA0)),
    ("Alt", k(0xA4)),
    ("Win", kx(0x5B)),
    ("RCtrl", kx(0xA3)),
    ("RShift", k(0xA1)),
    ("RAlt", kx(0xA5)),
    ("RWin", kx(0x5C)),
    ("Enter", k(0x0D)),
    ("NumEnter", kx(0x0D)),
    ("Esc", k(0x1B)),
    ("Tab", k(0x09)),
    ("Space", k(0x20)),
    ("Backspace", k(0x08)),
    ("Delete", kx(0x2E)),
    ("Insert", kx(0x2D)),
    ("Home", kx(0x24)),
    ("End", kx(0x23)),
    ("PageUp", kx(0x21)),
    ("PageDown", kx(0x22)),
    ("Up", kx(0x26)),
    ("Down", kx(0x28)),
    ("Left", kx(0x25)),
    ("Right", kx(0x27)),
    ("CapsLock", k(0x14)),
    ("NumLock", kx(0x90)),
    ("ScrollLock", k(0x91)),
    ("PrintScreen", kx(0x2C)),
    ("Pause", k(0x13)),
    ("Menu", kx(0x5D)),
    ("Num0", k(0x60)),
    ("Num1", k(0x61)),
    ("Num2", k(0x62)),
    ("Num3", k(0x63)),
    ("Num4", k(0x64)),
    ("Num5", k(0x65)),
    ("Num6", k(0x66)),
    ("Num7", k(0x67)),
    ("Num8", k(0x68)),
    ("Num9", k(0x69)),
    ("NumMultiply", k(0x6A)),
    ("NumAdd", k(0x6B)),
    ("NumSubtract", k(0x6D)),
    ("NumDecimal", k(0x6E)),
    ("NumDivide", kx(0x6F)),
    ("VolumeMute", kx(0xAD)),
    ("VolumeDown", kx(0xAE)),
    ("VolumeUp", kx(0xAF)),
    ("MediaNext", kx(0xB0)),
    ("MediaPrev", kx(0xB1)),
    ("MediaStop", kx(0xB2)),
    ("MediaPlay", kx(0xB3)),
    // US-layout punctuation, named by the character on the key.
    (";", k(0xBA)),
    ("=", k(0xBB)),
    (",", k(0xBC)),
    ("-", k(0xBD)),
    (".", k(0xBE)),
    ("/", k(0xBF)),
    ("`", k(0xC0)),
    ("[", k(0xDB)),
    ("\\", k(0xDC)),
    ("]", k(0xDD)),
    ("'", k(0xDE)),
    // Aliases (input only).
    ("Control", k(0xA2)),
    ("LCtrl", k(0xA2)),
    ("LShift", k(0xA0)),
    ("LAlt", k(0xA4)),
    ("Option", k(0xA4)),
    ("LWin", kx(0x5B)),
    ("Windows", kx(0x5B)),
    ("Super", kx(0x5B)),
    ("Cmd", kx(0x5B)),
    ("Return", k(0x0D)),
    ("Escape", k(0x1B)),
    ("Del", kx(0x2E)),
    ("Ins", kx(0x2D)),
    ("PgUp", kx(0x21)),
    ("PgDn", kx(0x22)),
    ("ArrowUp", kx(0x26)),
    ("ArrowDown", kx(0x28)),
    ("ArrowLeft", kx(0x25)),
    ("ArrowRight", kx(0x27)),
    ("Caps", k(0x14)),
    ("PrtSc", kx(0x2C)),
    ("Apps", kx(0x5D)),
    ("Semicolon", k(0xBA)),
    ("Equals", k(0xBB)),
    ("Comma", k(0xBC)),
    ("Minus", k(0xBD)),
    ("Period", k(0xBE)),
    ("Slash", k(0xBF)),
    ("Backquote", k(0xC0)),
    ("BracketLeft", k(0xDB)),
    ("Backslash", k(0xDC)),
    ("BracketRight", k(0xDD)),
    ("Quote", k(0xDE)),
    // Generic modifier codes Windows reports in some messages.
    ("Ctrl", k(0x11)),
    ("Shift", k(0x10)),
    ("Alt", k(0x12)),
];

pub fn is_modifier(vk: u16) -> bool {
    matches!(vk, 0x10..=0x12 | 0xA0..=0xA5 | 0x5B | 0x5C)
}

/// Sort order inside a combo: Ctrl, Alt, Shift, Win, then everything else.
fn modifier_rank(vk: u16) -> u8 {
    match vk {
        0x11 | 0xA2 | 0xA3 => 0,
        0x12 | 0xA4 | 0xA5 => 1,
        0x10 | 0xA0 | 0xA1 => 2,
        0x5B | 0x5C => 3,
        _ => 4,
    }
}

pub fn parse_key(name: &str) -> Option<Key> {
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    if let Some((_, key)) = NAMED.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)) {
        return Some(*key);
    }
    let upper = name.to_ascii_uppercase();
    let b = upper.as_bytes();
    if b.len() == 1 && (b[0].is_ascii_uppercase() || b[0].is_ascii_digit()) {
        return Some(k(b[0] as u16));
    }
    if let Some(n) = upper.strip_prefix('F').and_then(|n| n.parse::<u16>().ok()) {
        if (1..=24).contains(&n) {
            return Some(k(0x6F + n));
        }
    }
    // Escape hatch for keys without a name: VK_xx with a hex code.
    if let Some(hex) = upper.strip_prefix("VK_") {
        return u16::from_str_radix(hex, 16).ok().filter(|v| *v > 0 && *v < 0xFF).map(k);
    }
    None
}

pub fn key_name(key: Key) -> String {
    if key.vk == 0x0D {
        return if key.extended { "NumEnter" } else { "Enter" }.into();
    }
    if let Some((name, _)) = NAMED.iter().find(|(_, kk)| kk.vk == key.vk) {
        return (*name).into();
    }
    match key.vk {
        0x30..=0x39 | 0x41..=0x5A => (key.vk as u8 as char).to_string(),
        0x70..=0x87 => format!("F{}", key.vk - 0x6F),
        vk => format!("VK_{vk:02X}"),
    }
}

/// Parse `Ctrl+Shift+S` into keys in press order. Duplicates are dropped.
pub fn parse_combo(combo: &str) -> Result<Vec<Key>, String> {
    let combo = combo.trim();
    if combo.is_empty() {
        return Err("No key given".into());
    }
    let mut keys: Vec<Key> = Vec::new();
    // "+" separates keys, so a literal plus is spelled NumAdd or Shift+=.
    for part in combo.split('+') {
        let key = parse_key(part).ok_or_else(|| {
            if part.trim().is_empty() {
                format!("\"{combo}\" has an empty key; write the + key as NumAdd or Shift+=")
            } else {
                format!("Unknown key \"{}\"", part.trim())
            }
        })?;
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys.sort_by_key(|key| modifier_rank(key.vk));
    Ok(keys)
}

pub fn format_combo(keys: &[Key]) -> String {
    let mut sorted = keys.to_vec();
    sorted.sort_by_key(|key| modifier_rank(key.vk));
    sorted.iter().map(|key| key_name(*key)).collect::<Vec<_>>().join("+")
}

/// Normalise user input to the canonical spelling (`ctrl+s` -> `Ctrl+S`).
pub fn canonical_combo(combo: &str) -> Result<String, String> {
    parse_combo(combo).map(|keys| format_combo(&keys))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_names_case_insensitively() {
        assert_eq!(parse_key("ctrl"), Some(k(0xA2)));
        assert_eq!(parse_key("F6"), Some(k(0x75)));
        assert_eq!(parse_key("f24"), Some(k(0x87)));
        assert_eq!(parse_key("a"), Some(k(0x41)));
        assert_eq!(parse_key("7"), Some(k(0x37)));
        assert_eq!(parse_key("pgdn"), Some(kx(0x22)));
        assert_eq!(parse_key("VK_E2"), Some(k(0xE2)));
        assert_eq!(parse_key("F25"), None);
        assert_eq!(parse_key("nope"), None);
    }

    #[test]
    fn combos_sort_modifiers_first_and_format_canonically() {
        assert_eq!(canonical_combo("s+shift+control").unwrap(), "Ctrl+Shift+S");
        assert_eq!(canonical_combo(" alt + f4 ").unwrap(), "Alt+F4");
        assert_eq!(canonical_combo("win+shift+s").unwrap(), "Shift+Win+S");
        assert_eq!(canonical_combo("ctrl+ctrl+c").unwrap(), "Ctrl+C");
        assert_eq!(canonical_combo("numenter").unwrap(), "NumEnter");
        assert_eq!(canonical_combo("enter").unwrap(), "Enter");
    }

    #[test]
    fn errors_name_the_bad_part() {
        assert_eq!(parse_combo("ctrl+bogus").unwrap_err(), "Unknown key \"bogus\"");
        assert!(parse_combo("ctrl++").unwrap_err().contains("NumAdd"));
        assert!(parse_combo("").is_err());
    }

    #[test]
    fn every_named_key_roundtrips() {
        for (_, key) in NAMED {
            let name = key_name(*key);
            let parsed = parse_key(&name).unwrap_or_else(|| panic!("{name} does not parse"));
            assert_eq!(key_name(parsed), name);
        }
        for vk in (0x30..=0x39).chain(0x41..=0x5A).chain(0x70..=0x87) {
            assert_eq!(parse_key(&key_name(k(vk))), Some(k(vk)));
        }
    }

    #[test]
    fn modifiers_are_detected() {
        for name in ["Ctrl", "RCtrl", "Shift", "RShift", "Alt", "RAlt", "Win", "RWin"] {
            assert!(is_modifier(parse_key(name).unwrap().vk), "{name}");
        }
        assert!(!is_modifier(parse_key("A").unwrap().vk));
    }
}
