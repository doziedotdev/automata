//! Settings and the macro library on disk.
//!
//! One JSON file per macro under `<app data>/macros/`, written atomically (temp file then
//! rename) so a crash mid-save never corrupts a macro. Exported macros are wrapped in a
//! small envelope with a format version so future versions can read old files.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::model::{new_id, Macro};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub run_hotkey: String,
    pub pause_hotkey: String,
    pub record_hotkey: String,
    /// Countdown before a run or recording started from the window (not from a hotkey).
    pub countdown_secs: u32,
    pub show_hud: bool,
    pub minimize_while_recording: bool,
    pub record_keep_moves: bool,
    pub record_keep_waits: bool,
    pub record_merge_typing: bool,
    /// "system", "light" or "dark".
    pub theme: String,
    pub onboarded: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            run_hotkey: "F6".into(),
            pause_hotkey: "F7".into(),
            record_hotkey: "F9".into(),
            countdown_secs: 3,
            show_hud: true,
            minimize_while_recording: true,
            record_keep_moves: true,
            record_keep_waits: true,
            record_merge_typing: true,
            theme: "system".into(),
            onboarded: false,
        }
    }
}

const FORMAT: u32 = 1;
/// Earlier versions kept per macro in `history/<id>/`.
const HISTORY_KEEP: usize = 20;

#[derive(Serialize, Deserialize)]
struct Envelope {
    automata: u32,
    #[serde(rename = "macro")]
    m: Macro,
}

pub struct LoadReport {
    pub macros: Vec<Macro>,
    /// Files that could not be read, so the UI can say so instead of silently dropping them.
    pub broken: Vec<String>,
}

pub struct Store {
    dir: PathBuf,
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes).map_err(|e| format!("Could not write {}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| format!("Could not save {}: {e}", path.display()))
}

impl Store {
    pub fn new(dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(dir.join("macros"));
        Store { dir }
    }

    fn macro_path(&self, id: &str) -> Result<PathBuf, String> {
        if !valid_id(id) {
            return Err(format!("Invalid macro id \"{id}\""));
        }
        Ok(self.dir.join("macros").join(format!("{id}.json")))
    }

    pub fn load_macros(&self) -> LoadReport {
        let mut macros = Vec::new();
        let mut broken = Vec::new();
        if let Ok(entries) = fs::read_dir(self.dir.join("macros")) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("json") {
                    continue;
                }
                match fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|s| serde_json::from_str::<Macro>(&s).map_err(|e| e.to_string())) {
                    Ok(m) => macros.push(m),
                    Err(_) => broken.push(path.file_name().unwrap_or_default().to_string_lossy().into_owned()),
                }
            }
        }
        macros.sort_by(|a, b| a.created.cmp(&b.created).then_with(|| a.name.cmp(&b.name)));
        LoadReport { macros, broken }
    }

    pub fn save_macro(&self, m: &Macro) -> Result<(), String> {
        let json = serde_json::to_vec_pretty(m).map_err(|e| e.to_string())?;
        let path = self.macro_path(&m.id)?;
        self.keep_version(&m.id, &path);
        write_atomic(&path, &json)
    }

    /// Before overwriting, keep the previous file as a timestamped version (at most one
    /// per minute, the newest `HISTORY_KEEP` per macro) in `history/<id>/`.
    fn keep_version(&self, id: &str, path: &Path) {
        let Ok(prev) = fs::metadata(path).and_then(|m| m.modified()) else { return };
        let minute = prev.duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 60).unwrap_or(0);
        let dir = self.dir.join("history").join(id);
        let target = dir.join(format!("{minute}.json"));
        if target.exists() || fs::create_dir_all(&dir).is_err() || fs::copy(path, &target).is_err() {
            return;
        }
        if let Ok(entries) = fs::read_dir(&dir) {
            let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
            files.sort();
            let excess = files.len().saturating_sub(HISTORY_KEEP);
            for old in &files[..excess] {
                let _ = fs::remove_file(old);
            }
        }
    }

    /// Deleting moves the macro to `trash/`, so a mistake can always be undone by hand.
    pub fn delete_macro(&self, id: &str) -> Result<(), String> {
        let path = self.macro_path(id)?;
        if !path.exists() {
            return Ok(());
        }
        let trash = self.dir.join("trash");
        fs::create_dir_all(&trash).map_err(|e| format!("Could not delete {}: {e}", path.display()))?;
        let target = trash.join(format!("{id}.json"));
        let _ = fs::remove_file(&target);
        fs::rename(&path, &target).map_err(|e| format!("Could not delete {}: {e}", path.display()))
    }

    pub fn load_settings(&self) -> Settings {
        fs::read_to_string(self.dir.join("settings.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    pub fn save_settings(&self, s: &Settings) -> Result<(), String> {
        let json = serde_json::to_vec_pretty(s).map_err(|e| e.to_string())?;
        write_atomic(&self.dir.join("settings.json"), &json)
    }
}

pub fn export_macro(path: &Path, m: &Macro) -> Result<(), String> {
    let json = serde_json::to_vec_pretty(&Envelope { automata: FORMAT, m: m.clone() }).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| format!("Could not write {}: {e}", path.display()))
}

/// Read a shared macro. It always gets a fresh id so importing twice never overwrites.
pub fn import_macro(path: &Path, now: u64) -> Result<Macro, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("Could not read {}: {e}", path.display()))?;
    parse_import(&text, now)
}

fn parse_import(text: &str, now: u64) -> Result<Macro, String> {
    let value: serde_json::Value = serde_json::from_str(text).map_err(|_| "This file is not an Automata macro (it is not valid JSON).".to_string())?;
    let mut m: Macro = if let Some(version) = value.get("automata").and_then(|v| v.as_u64()) {
        if version > FORMAT as u64 {
            return Err("This macro was made with a newer version of Automata. Update Automata to open it.".into());
        }
        serde_json::from_value(value.get("macro").cloned().unwrap_or_default()).map_err(|e| format!("This macro file is damaged: {e}"))?
    } else {
        serde_json::from_value(value).map_err(|_| "This file is not an Automata macro.".to_string())?
    };
    m.id = new_id();
    m.hotkey = None; // the sender's hotkeys may clash with the receiver's
    m.created = now;
    m.updated = now;
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Action, Step};

    fn sample() -> Macro {
        Macro {
            id: "abc".into(),
            name: "Farm".into(),
            steps: vec![Step::new("s1", Action::Wait { ms: 100, jitter_ms: 0 })],
            repeat: 3,
            speed: 1.0,
            hotkey: Some("F8".into()),
            created: 1,
            updated: 2,
        }
    }

    fn temp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("automata-test-{name}-{}", new_id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn save_load_delete_roundtrip() {
        let dir = temp_dir("store");
        let store = Store::new(dir.clone());
        store.save_macro(&sample()).unwrap();
        fs::write(dir.join("macros").join("broken.json"), "{ nope").unwrap();
        let report = store.load_macros();
        assert_eq!(report.macros, vec![sample()]);
        assert_eq!(report.broken, vec!["broken.json".to_string()]);
        store.delete_macro("abc").unwrap();
        store.delete_macro("abc").unwrap();
        assert!(store.load_macros().macros.is_empty());
        // Deleted macros are kept in trash/, recoverable by hand.
        assert!(dir.join("trash").join("abc.json").exists());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn saving_over_a_macro_keeps_the_previous_version() {
        let dir = temp_dir("history");
        let store = Store::new(dir.clone());
        let mut m = sample();
        store.save_macro(&m).unwrap();
        m.name = "Farm v2".into();
        store.save_macro(&m).unwrap();
        let versions: Vec<_> = fs::read_dir(dir.join("history").join("abc")).unwrap().flatten().collect();
        assert_eq!(versions.len(), 1);
        let old = fs::read_to_string(versions[0].path()).unwrap();
        assert!(old.contains("\"Farm\""), "the previous version was kept");
        assert_eq!(store.load_macros().macros[0].name, "Farm v2");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn renaming_rewrites_the_same_file_and_keeps_everything_that_points_at_the_id() {
        let dir = temp_dir("rename");
        let store = Store::new(dir.clone());
        let mut m = sample();
        store.save_macro(&m).unwrap();
        m.name = "Night farm".into();
        store.save_macro(&m).unwrap();

        let files: Vec<_> = fs::read_dir(dir.join("macros")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(files, vec!["abc.json".to_string()], "no file is created or left behind under the old or new name");
        let loaded = store.load_macros().macros;
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].id, "abc", "hotkey bindings and the open macro are keyed by id");
        assert_eq!(loaded[0].name, "Night farm");
        assert_eq!(loaded[0].hotkey.as_deref(), Some("F8"));
        assert_eq!(loaded[0].steps, sample().steps);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn ids_cannot_escape_the_library() {
        let store = Store::new(temp_dir("ids"));
        let mut m = sample();
        m.id = "..\\..\\evil".into();
        assert!(store.save_macro(&m).is_err());
        assert!(store.delete_macro("../x").is_err());
    }

    #[test]
    fn settings_fill_missing_fields_with_defaults() {
        let s: Settings = serde_json::from_str(r#"{"runHotkey":"F8"}"#).unwrap();
        assert_eq!(s.run_hotkey, "F8");
        assert_eq!(s.record_hotkey, "F9");
        assert_eq!(s.countdown_secs, 3);
    }

    #[test]
    fn import_reads_envelopes_and_bare_macros_and_refuses_the_future() {
        let env = serde_json::to_string(&Envelope { automata: 1, m: sample() }).unwrap();
        let m = parse_import(&env, 99).unwrap();
        assert_ne!(m.id, "abc");
        assert_eq!(m.hotkey, None);
        assert_eq!(m.created, 99);
        assert_eq!(m.steps, sample().steps);

        let bare = serde_json::to_string(&sample()).unwrap();
        assert_eq!(parse_import(&bare, 5).unwrap().name, "Farm");

        assert!(parse_import(r#"{"automata": 99, "macro": {}}"#, 0).unwrap_err().contains("newer version"));
        assert!(parse_import("hello", 0).is_err());
        assert!(parse_import(r#"{"x": 1}"#, 0).is_err());
    }
}
