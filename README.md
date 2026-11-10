# Automata

Record, write and run mouse and keyboard macros on Windows. Every step is a card you can read and change; a loop is the lacing that ties cards together.

```
repeat forever {
  click 15x every 50ms at 1204, 640
  wait 15s ±2s
  press ctrl+s
  type "gg" every 40ms
}
```

## What it does

- **Steps you can read.** Click, double click, hold and release buttons, move (instantly, smoothly, or curved like a hand), drag, scroll, press keys and combos, hold keys, type text, wait (exact, ± random, or a range), and loops, nested as deep as you like.
- **Macros of macros.** Add a Run macro step to reuse a saved macro by reference. It uses its own run count and speed, then the caller continues. Wrap the step in a loop to run it several times. Calls cannot form cycles or go more than eight macros deep, including the started macro. A macro set to run forever never returns to later steps. Pause, stop and Esc work inside calls too.
- **Record and get editable steps back.** Press **F9**, do the task, press **Esc** or **F9** to end it. The recording comes back as clicks, drags, key combos, typed text and waits, not an opaque blob. You choose whether to keep mouse movement, keep pauses, and merge typing into text, with a live preview.
- **Write it as text.** The Script view (Ctrl+E) is the same macro in plain language; `click 15x wait 15 secs click 15x` is a valid program. Copy steps in the chain (Ctrl+C) to get text; paste text (Ctrl+V) to get steps.
- **Game-grade input.** Keys are sent as hardware scan codes. Mouse movement is recorded as raw device motion when a game has captured the cursor, and replayed the same way.
- **Always stoppable.** Global hotkeys work over fullscreen games: **F6** run/stop, **F7** pause, **F9** record, plus an optional hotkey per macro. **Esc** also stops a running macro and ends a recording; it is only watched during a run or a recording and still reaches the app you are in. Stopping releases anything the macro was holding down.
- **A run bar that stays out of the way.** A small always-on-top bar shows the current step and the stop key. It never takes focus, and clicks pass through it.
- **Safety rails.** A countdown before runs started from the window; a run stops itself rather than click Automata's own window or type into it; a warning when the target app runs as administrator (Windows blocks input to those).
- **Rename in place.** Right-click a macro (or use its ⋯ menu) and choose Rename, double-click its name, or press **F2**. Enter saves, Esc cancels. Names are trimmed, cannot be empty and cannot repeat another macro's name (any letter case). Hotkeys and the open macro follow the rename.
- **Shareable.** Export a macro to a `.automata.json` file that also carries every macro it runs. A file that carries other macros needs Automata 0.2 or later to import; older versions say it was made with a newer version. Imported macros get fresh ids and unique names.

## Keyboard

| Where | Keys |
|---|---|
| Anywhere (global) | F6 run/stop · F7 pause · F9 record (changeable in Settings) · Esc stops a run or ends a recording |
| App | Ctrl+Enter run · Ctrl+E chain/script · Ctrl+N new macro · Ctrl+F search · Ctrl+, settings · Ctrl+Z / Ctrl+Y undo/redo |
| Chain | ↑↓ select (Shift extends) · Alt+↑↓ move · A add · Enter edit · Del delete · Ctrl+D duplicate · Ctrl+G loop the selection · Ctrl+Shift+G unloop · Ctrl+/ skip · Ctrl+C / Ctrl+X / Ctrl+V as text |
| Fields | ↑↓ adjust (Shift ×10) · durations accept `250ms`, `1.5s`, `2m` |

## Script reference

```
click [left|right|middle|x1|x2] [15x] [every 50ms] [at X, Y] [hold 20ms] [jitter 3px] [±10ms]
right click · double click
mousedown [button] [at X, Y] · mouseup [button]
move to X, Y [over 300ms] [human|ease|linear]      move by DX, DY   (raw motion, for games)
drag [button] from X, Y to X, Y [over 400ms]        drag by DX, DY
scroll up|down|left|right [N] [at X, Y]
press ctrl+s [3x] [every 100ms] [hold 50ms]         hold w for 2s
keydown shift · keyup shift
type "text" [every 30ms]
wait 15s · wait 2s ±300ms · wait 1-3s
repeat 3x { … } · repeat forever { … }
run "Macro name"         also accepts run macro "Macro name"
skip <step>              keep a step but don't run it
// note                  after a step, becomes its note
```

Statements end at a new line, a `;` or `,`, or where the next command starts. Durations need a unit (`ms`, `s`, `m`). A repeated click or press with no interval runs at 100 ms; write `every 0ms` for as fast as possible.

Run names match saved macros without regard to letter case. Renames keep the reference intact. Unknown names are errors; a deleted reference prints as `[Deleted macro: id]` so it cannot silently become another step. A macro used by another macro cannot be deleted until those Run macro steps are removed, even when skipped or inside a skipped loop.

## Notes

- Input is injected with `SendInput`, the way Windows sends synthetic input. It is not hidden from games or anti-cheat; some games forbid macros.
- Apps running as administrator only accept input from apps that also run as administrator.
- Macros are stored as JSON in `%APPDATA%\com.automata.app\macros`, one `<id>.json` file per macro. The name lives inside the file, so renaming never moves the file.

## Fixes in 0.2.1

- Starting a macro with its own hotkey no longer deadlocks the macro library. This also prevents later edits and run requests from hanging behind that lock.

## Development

Requirements: Rust (MSVC toolchain), the Visual Studio C++ Build Tools, Bun, and WebView2 (built into Windows 11).

```bash
bun install
bun tauri dev        # run the app
bun run dev          # UI only, in a browser, with a mock backend
bun test src/lib     # script language and step-tree tests
bun run check        # type check
cd src-tauri && cargo test --lib                 # engine, recorder, keys, storage tests
cd src-tauri && cargo test --lib -- --ignored    # live check: moves the real cursor briefly
bun tauri build      # release exe and installer (src-tauri/target/release/bundle/nsis)
```

Layout:

- `src-tauri/src/engine.rs` runs macros: deadline timing on a pausable clock, instant stop, held input released on exit.
- `src-tauri/src/os.rs` is the input thread: global hotkeys, recording through low-level hooks plus Raw Input, the point picker, and the Esc watcher that stops a run or ends a recording (decision logic in `stop_key.rs`; `capture.rs` decides which injected input recording and picking accept).
- `src-tauri/src/coalesce.rs` turns a raw recording into readable steps.
- `src-tauri/src/input.rs` sends input with `SendInput` (scan codes, absolute and relative mouse).
- `src/lib/script.ts` is the text language (parser and printer, round-trip tested).
- `src/lib/ui/` holds the editor: the chain of step cards, the Script view, the recording review and the run bar (`src/routes/hud`).
