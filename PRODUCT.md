# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

(A Tauri 2 desktop app for Windows: the interface is a web UI in WebView2, the input engine is native Rust.)

## Stack

Tauri 2, SvelteKit (SPA, adapter-static), TypeScript, Bun. Rust backend talks to Win32 directly (`SendInput`, low-level hooks, Raw Input, `RegisterHotKey`). Windows only for now.

## Users

The author first, then people they share it with. Two jobs, often by the same person:

- **Gamers** automating repetitive input in fullscreen games: clicking, holding keys, timed loops, recorded routines.
- **Desktop power users** automating repetitive work in ordinary Windows apps: clicking through forms, typing text, shortcuts, drags.

Shared users arrive with no context from the author, so the app must teach itself.

## Product Purpose

Automata turns repetitive mouse and keyboard work into small programs you can record, read, edit, and loop. Success: a user records or writes a routine in under a minute, trusts what it will do before running it, and can always stop it instantly.

## Positioning

Not a fixed-rate autoclicker. Three things together:

1. **Programmable.** Clicks, waits, moves, drags, scrolls, key presses, typed text, nested loops and references to other saved macros, editable as blocks or as a plain-text script that stays in sync. Called macros keep their own run count and speed; shared files carry their dependencies.
2. **Recorded actions become editable steps.** A recording is converted into clicks, drags, combos, typed text and waits you can read and change, not an opaque blob.
3. **Game-grade fidelity.** Keys replay as hardware scan codes; mouse motion records and replays as raw relative motion when the cursor is captured by a game.

## Operating Context

- Automata usually sits behind another app or a fullscreen game while it runs; global hotkeys (default F6 run/stop, F9 record) and a small always-on-top HUD are the main surfaces during a run.
- Hands are on the keyboard and mouse; the macro is moving the same mouse, so stopping must never depend on clicking.
- Macros are shared as files between people.

## Capabilities and Constraints

- Input is injected with `SendInput`. Events carry Windows' injected flag; Automata does not hide or spoof that, and makes no attempt to evade anti-cheat. Some games forbid macros; that is the user's call.
- Windows blocks input from a normal process into apps running as administrator (UIPI). Automata must say so rather than fail silently.
- Coordinates are physical screen pixels on the virtual desktop (multi-monitor, per-monitor DPI aware).
- Terminology: a **macro** is a named program; a **step** is one action; a **loop** repeats steps; a **recording** is captured input before it becomes steps; a **run** is one execution.

## Brand Commitments

Name: **Automata**. No other brand assets exist yet.

## Evidence on Hand

None. No users, testimonials, or benchmarks exist; do not invent any.

## Product Principles

1. **Stop is always one key away.** Every run and recording can be stopped by a global hotkey, and the stop key is always visible while something is running.
2. **What you record is what you can read.** Recordings become plain, editable steps; nothing the app does is hidden from the user.
3. **Fidelity over cleverness.** Timing is precise, input looks like real hardware input, and replay does what was recorded.
4. **Trust before running.** A macro reads like a sentence, so you know what it will do before pressing Run.
5. **Teach in place.** Shared users get guidance where they need it (empty states, first run), not in a manual.

## Accessibility & Inclusion

Fully keyboard-operable editor; respects reduced motion; WCAG AA contrast in light and dark themes.
