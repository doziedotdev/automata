//! The macro document: what gets saved, shared, edited in the UI and executed by the engine.
//!
//! The JSON shape here is the contract with the frontend (`src/lib/types.ts`) and with
//! exported `.automata.json` files, so changes must stay backwards compatible: new fields
//! get `#[serde(default)]`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MouseButton {
    #[default]
    Left,
    Right,
    Middle,
    X1,
    X2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Curve {
    Instant,
    Linear,
    #[default]
    Ease,
    Human,
}

/// One recorded mouse sample: `[ms since path start, x, y, dx, dy]`.
///
/// `x`/`y` are the absolute cursor position (desktop replay); `dx`/`dy` are the raw device
/// motion since the previous sample (game replay, where the cursor is captured and absolute
/// positions mean nothing).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sample(pub u32, pub i32, pub i32, pub i32, pub i32);

impl Sample {
    pub fn t(&self) -> u32 {
        self.0
    }
    pub fn pos(&self) -> Point {
        Point { x: self.1, y: self.2 }
    }
}

fn one() -> u32 {
    1
}
fn yes() -> bool {
    true
}
fn normal_speed() -> f64 {
    1.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    /// Click `count` times, one click every `interval_ms` (down to down).
    Click {
        #[serde(default)]
        button: MouseButton,
        #[serde(default = "one")]
        count: u32,
        #[serde(default)]
        interval_ms: u32,
        #[serde(default)]
        hold_ms: u32,
        /// Move here first. `None` clicks wherever the cursor is.
        #[serde(default)]
        at: Option<Point>,
        /// Random offset (pixels) applied to `at` for every click.
        #[serde(default)]
        jitter_px: u32,
        /// Random +/- variation (ms) applied to every interval.
        #[serde(default)]
        jitter_ms: u32,
    },
    Press {
        #[serde(default)]
        button: MouseButton,
        #[serde(default)]
        at: Option<Point>,
    },
    Release {
        #[serde(default)]
        button: MouseButton,
        #[serde(default)]
        at: Option<Point>,
    },
    /// Move to `to` (or by `to` when `relative`).
    Move {
        to: Point,
        #[serde(default)]
        relative: bool,
        #[serde(default)]
        duration_ms: u32,
        #[serde(default)]
        curve: Curve,
    },
    /// Press at `from` (or the current position), move to `to`, release.
    /// A recorded drag carries its exact `path` and replays that instead.
    Drag {
        #[serde(default)]
        button: MouseButton,
        #[serde(default)]
        from: Option<Point>,
        to: Point,
        #[serde(default)]
        duration_ms: u32,
        #[serde(default)]
        curve: Curve,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        path: Vec<Sample>,
        #[serde(default)]
        relative: bool,
    },
    /// Recorded mouse movement, replayed with its original timing.
    Path {
        samples: Vec<Sample>,
        #[serde(default)]
        relative: bool,
    },
    /// Wheel notches. Positive `dy` scrolls down, positive `dx` scrolls right.
    Scroll {
        #[serde(default)]
        dx: i32,
        #[serde(default)]
        dy: i32,
        #[serde(default)]
        at: Option<Point>,
    },
    /// Press a key or combo such as `Ctrl+Shift+S`.
    Key {
        keys: String,
        #[serde(default = "one")]
        count: u32,
        #[serde(default)]
        interval_ms: u32,
        #[serde(default)]
        hold_ms: u32,
    },
    KeyDown {
        keys: String,
    },
    KeyUp {
        keys: String,
    },
    /// Type text with real key presses for the current keyboard layout.
    Type {
        text: String,
        #[serde(default)]
        delay_ms: u32,
    },
    Wait {
        ms: u32,
        #[serde(default)]
        jitter_ms: u32,
    },
    /// Repeat `steps`. `times == 0` repeats until stopped.
    Repeat {
        #[serde(default)]
        times: u32,
        #[serde(default)]
        steps: Vec<Step>,
    },
    /// Run another saved macro by id, as if its Run button were pressed: its own
    /// repeat count and speed, then on to the next step.
    Call {
        macro_id: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Step {
    pub id: String,
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(flatten)]
    pub action: Action,
}

impl Step {
    pub fn new(id: impl Into<String>, action: Action) -> Self {
        Step { id: id.into(), enabled: true, note: None, action }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Macro {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub steps: Vec<Step>,
    /// How many times to run the whole macro. `0` runs until stopped.
    #[serde(default = "one")]
    pub repeat: u32,
    /// Playback speed multiplier; `2.0` halves every wait and duration.
    #[serde(default = "normal_speed")]
    pub speed: f64,
    /// Optional global hotkey that starts and stops this macro.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hotkey: Option<String>,
    #[serde(default)]
    pub created: u64,
    #[serde(default)]
    pub updated: u64,
}

/// Short random id, unique enough for steps inside one library.
pub fn new_id() -> String {
    const ALPHABET: &[u8] = b"abcdefghijkmnpqrstuvwxyz23456789";
    (0..10).map(|_| ALPHABET[fastrand::usize(..ALPHABET.len())] as char).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_json_is_flat_and_tagged() {
        let s = Step::new(
            "a1",
            Action::Click {
                button: MouseButton::Right,
                count: 15,
                interval_ms: 50,
                hold_ms: 0,
                at: Some(Point { x: 10, y: 20 }),
                jitter_px: 0,
                jitter_ms: 0,
            },
        );
        let v = serde_json::to_value(&s).unwrap();
        assert_eq!(v["kind"], "click");
        assert_eq!(v["button"], "right");
        assert_eq!(v["count"], 15);
        assert_eq!(v["at"]["x"], 10);
        assert_eq!(v["enabled"], true);
        let back: Step = serde_json::from_value(v).unwrap();
        assert_eq!(back, s);
    }

    #[test]
    fn missing_fields_take_defaults() {
        let s: Step = serde_json::from_str(r#"{"id":"x","kind":"click"}"#).unwrap();
        match s.action {
            Action::Click { button, count, interval_ms, at, .. } => {
                assert_eq!(button, MouseButton::Left);
                assert_eq!(count, 1);
                assert_eq!(interval_ms, 0);
                assert_eq!(at, None);
            }
            other => panic!("unexpected {other:?}"),
        }
        assert!(s.enabled);
    }

    #[test]
    fn nested_repeat_and_samples_roundtrip() {
        let json = r#"{
            "id":"m","name":"Farm","repeat":0,"speed":1.5,
            "steps":[{"id":"r","kind":"repeat","times":3,"steps":[
                {"id":"p","kind":"path","relative":true,"samples":[[0,1,2,3,4],[8,5,6,7,8]]},
                {"id":"w","kind":"wait","ms":15000}
            ]}]
        }"#;
        let m: Macro = serde_json::from_str(json).unwrap();
        assert_eq!(m.repeat, 0);
        let Action::Repeat { times, steps } = &m.steps[0].action else { panic!() };
        assert_eq!(*times, 3);
        let Action::Path { samples, relative } = &steps[0].action else { panic!() };
        assert!(*relative);
        assert_eq!(samples[1], Sample(8, 5, 6, 7, 8));
        let again: Macro = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert_eq!(again, m);
    }
}
