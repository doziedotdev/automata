---
name: Automata
description: Mouse and keyboard macros you read as a chain of punched cards, laced into loops, run by a shuttle.
colors:
  ground: "#12141f"
  ground-2: "#0e1019"
  rail: "#161927"
  card: "#1d2131"
  card-hover: "#22273a"
  card-sel: "#242a44"
  line: "#2a3045"
  line-2: "#3a4159"
  ink: "#ebe7db"
  ink-2: "#b1b5c4"
  ink-3: "#8a90a6"
  hole: "#0a0c13"
  hole-rim: "#343b52"
  indigo: "#7d8df4"
  indigo-strong: "#5568e0"
  indigo-tint: "rgb(111 128 242 / 0.16)"
  madder: "#e0634d"
  madder-strong: "#c2412c"
  madder-tint: "rgb(217 85 63 / 0.15)"
  weld: "#e9b949"
  weld-tint: "rgb(233 185 73 / 0.14)"
  woad: "#5cb892"
  thread-mouse: "#8d9bf3"
  thread-motion: "#6fb4c8"
  thread-keys: "#d2a879"
  thread-time: "#8a8a85"
  thread-loop: "#ebe7db"
  on-thread: "#ffffff"
  ground-light: "#e4e8e1"
  ground-2-light: "#d8ded4"
  rail-light: "#dbe1d7"
  card-light: "#f4f6f1"
  card-hover-light: "#eef1ea"
  card-sel-light: "#e4e8fa"
  line-light: "#c8cfc3"
  line-2-light: "#aab3a5"
  ink-light: "#1b1f2c"
  ink-2-light: "#434a59"
  ink-3-light: "#5a6170"
  hole-light: "#bcc4b6"
  hole-rim-light: "#a3ac9d"
  indigo-light: "#3d50c8"
  indigo-tint-light: "rgb(61 80 200 / 0.12)"
  madder-light: "#b23d29"
  madder-tint-light: "rgb(178 61 41 / 0.1)"
  weld-light: "#a87908"
  weld-tint-light: "rgb(196 145 20 / 0.16)"
  woad-light: "#2e7a5c"
  thread-mouse-light: "#4c5fd6"
  thread-motion-light: "#2f87a0"
  thread-keys-light: "#a8743f"
  thread-time-light: "#7a7a72"
  thread-loop-light: "#1b1f2c"
typography:
  display:
    fontFamily: "'Segoe UI Variable Display', 'Segoe UI', system-ui, sans-serif"
    fontSize: "30px"
    fontWeight: 600
    lineHeight: 1.15
    letterSpacing: "-0.015em"
  headline:
    fontFamily: "'Segoe UI Variable Display', 'Segoe UI', system-ui, sans-serif"
    fontSize: "24px"
    fontWeight: 600
    lineHeight: 1.2
    letterSpacing: "-0.01em"
  title:
    fontFamily: "'Segoe UI Variable Display', 'Segoe UI', system-ui, sans-serif"
    fontSize: "18px"
    fontWeight: 600
    lineHeight: 1.3
  body:
    fontFamily: "'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif"
    fontSize: "14px"
    fontWeight: 400
    lineHeight: 1.45
    fontFeature: "tnum"
  value:
    fontFamily: "'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif"
    fontSize: "14px"
    fontWeight: 600
    lineHeight: 1.45
    fontFeature: "tnum"
  small:
    fontFamily: "'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 400
    lineHeight: 1.45
    fontFeature: "tnum"
  label:
    fontFamily: "'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 600
    lineHeight: 1.45
    fontFeature: "tnum"
  caption:
    fontFamily: "'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 400
    lineHeight: 1.45
    fontFeature: "tnum"
  count:
    fontFamily: "'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 700
    lineHeight: 1.45
    fontFeature: "tnum"
  keycap:
    fontFamily: "'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 600
    lineHeight: 1
  code:
    fontFamily: "'Cascadia Mono', 'Cascadia Code', Consolas, monospace"
    fontSize: "13px"
    fontWeight: 400
    lineHeight: "22px"
  hud-numeral:
    fontFamily: "'Segoe UI Variable Display', 'Segoe UI', system-ui, sans-serif"
    fontSize: "34px"
    fontWeight: 700
    lineHeight: 1
    fontFeature: "tnum"
rounded:
  token: "3px"
  sm: "4px"
  md: "6px"
  lg: "10px"
  lacing: "14px"
  full: "999px"
spacing:
  hairline: "2px"
  word: "5px"
  chain: "6px"
  control: "8px"
  field-x: "10px"
  card-x: "12px"
  button-x: "14px"
  column-right: "28px"
  column-left: "34px"
components:
  button-primary:
    backgroundColor: "{colors.indigo-strong}"
    textColor: "{colors.on-thread}"
    typography: "{typography.value}"
    rounded: "{rounded.md}"
    height: "34px"
    padding: "0 14px"
  button-secondary:
    backgroundColor: "{colors.card}"
    textColor: "{colors.ink}"
    typography: "{typography.value}"
    rounded: "{rounded.md}"
    height: "34px"
    padding: "0 14px"
  button-secondary-hover:
    backgroundColor: "{colors.card-hover}"
  button-danger:
    backgroundColor: "{colors.madder-strong}"
    textColor: "{colors.on-thread}"
    typography: "{typography.value}"
    rounded: "{rounded.md}"
    height: "34px"
    padding: "0 14px"
  button-quiet:
    backgroundColor: "transparent"
    textColor: "{colors.ink-2}"
    typography: "{typography.value}"
    rounded: "{rounded.md}"
    height: "34px"
    padding: "0 14px"
  button-quiet-hover:
    backgroundColor: "{colors.card}"
    textColor: "{colors.ink}"
  button-small:
    typography: "{typography.label}"
    height: "28px"
    padding: "0 10px"
  icon-button:
    textColor: "{colors.ink-2}"
    rounded: "{rounded.md}"
    size: "28px"
  icon-button-hover:
    backgroundColor: "{colors.card-hover}"
    textColor: "{colors.ink}"
  field:
    backgroundColor: "{colors.ground-2}"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    rounded: "{rounded.md}"
    height: "32px"
    padding: "0 10px"
  value-token:
    textColor: "{colors.ink}"
    typography: "{typography.value}"
    rounded: "{rounded.token}"
    padding: "0 2px"
  value-token-hover:
    backgroundColor: "{colors.indigo-tint}"
  keycap:
    backgroundColor: "{colors.card}"
    textColor: "{colors.ink}"
    typography: "{typography.keycap}"
    rounded: "{rounded.sm}"
    height: "20px"
    padding: "0 5px"
  step-card:
    backgroundColor: "{colors.card}"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    rounded: "{rounded.md}"
    padding: "6px 12px 6px 8px"
    height: "52px"
  step-card-hover:
    backgroundColor: "{colors.card-hover}"
  step-card-selected:
    backgroundColor: "{colors.card-sel}"
  step-card-skipped:
    backgroundColor: "transparent"
  loop-count:
    backgroundColor: "{colors.ground}"
    textColor: "{colors.ink-2}"
    typography: "{typography.count}"
    rounded: "{rounded.full}"
    padding: "1px 6px"
  ribbon:
    backgroundColor: "{colors.ground-2}"
    rounded: "{rounded.sm}"
    height: "20px"
    padding: "3px 4px"
  view-switch:
    backgroundColor: "{colors.ground-2}"
    textColor: "{colors.ink-2}"
    typography: "{typography.label}"
    rounded: "{rounded.md}"
    padding: "2px"
  view-switch-on:
    backgroundColor: "{colors.card}"
    textColor: "{colors.ink}"
  library-row:
    textColor: "{colors.ink}"
    typography: "{typography.value}"
    rounded: "{rounded.md}"
    padding: "8px 36px 9px 10px"
  library-row-active:
    backgroundColor: "{colors.card-sel}"
  status-bar:
    backgroundColor: "{colors.ground-2}"
    textColor: "{colors.ink-2}"
    typography: "{typography.small}"
    height: "36px"
    padding: "0 10px 0 16px"
  sheet:
    backgroundColor: "{colors.card}"
    textColor: "{colors.ink}"
    rounded: "{rounded.lg}"
    width: "560px"
  menu:
    backgroundColor: "{colors.card}"
    textColor: "{colors.ink}"
    rounded: "{rounded.lg}"
    width: "360px"
  toast:
    backgroundColor: "{colors.card}"
    textColor: "{colors.ink}"
    rounded: "{rounded.lg}"
    padding: "7px 6px 7px 14px"
  switch:
    backgroundColor: "{colors.line-2}"
    rounded: "{rounded.full}"
    width: "40px"
    height: "22px"
  switch-on:
    backgroundColor: "{colors.indigo-strong}"
  hud-pill:
    backgroundColor: "{colors.rail}"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    height: "64px"
---

# Design System: Automata

## Overview

**Creative North Star: "The Jacquard Chain"**

A macro is a chain of punched cards. Each step is a pressboard card with three punch positions down its left edge, a stamped two-digit number, and a sentence whose values are underlined so you can change them in place. A loop is a cord laced from its card around the cards it repeats, carrying the count. During a run a weld-yellow shuttle rides the punched edge to the active card, the card's edge doubles, the loop's lacing lights and its counter ticks, and the ribbon above the chain weaves forward. The whole system is built so that a person reads what a macro will do before pressing Run, and can see at a glance what it is doing while it runs behind a game.

Dark is indigo-dyed cloth; light is grey-green pressboard, never cream. Surfaces are flat, tonal and dense: a 272px library rail, a 36px status bar, and cards packed 6px apart. Colour is rationed by job, not decoration. Indigo thread selects and acts, madder red records, stops and deletes, weld yellow means "running now", woad green means done and ready. Everything else is cloth, card and bone ink.

Type is one Windows-native family set at one working size. The chain does not get bigger or smaller to show importance; it ranks by weight (400 words, 600 values, 700 counts) and by its stamped numbers. Numerals are tabular everywhere so counters, clocks and coordinates do not jitter while they tick.

**Key Characteristics:**
- Steps are sentences on cards; every editable value is an underlined word.
- A three-hole punch column encodes each step's kind and doubles as the drag handle.
- Loops are drawn as a lacing cord with a count badge, not as indentation alone.
- State reads by form as well as hue: running doubles the edge, skipped strikes through and dashes the edge.
- One family, one chain size, weight ranking, tabular numerals, keycaps for every key.
- Flat tonal layering; shadows only on floating surfaces.
- Motion is a 160 to 220ms exponential ease-out; reduced motion keeps every state without travel.

## Colors

A dyer's palette on dark indigo cloth: four named dyes with fixed jobs, five thread colours for step kinds, and a cool neutral ramp for cloth, card and line. The light theme re-dyes every role onto grey-green pressboard (each `-light` token pairs with the dark token of the same name).

### Primary
- **Indigo Thread** (#7d8df4; light #3d50c8): selection and the primary action. Selected card border, the editable-value underline, focus rings, the drop line while dragging, inline actions ("straighten", "or where the mouse is"), the active Add-menu row and the proof preview's target ring. **Indigo Strong** (#5568e0) fills the Run button and the on state of switches; in light it collapses onto the base indigo. **Indigo Tint** washes hovered and focused values, text selection and the active menu row.

### Secondary
- **Madder Red** (#e0634d; light #b23d29): record, stop, delete, error. The Record button's dot, the recording lamp (blinking), Stop and Stop-recording buttons (filled with **Madder Strong**, #c2412c), the delete icon's hover, the danger menu row, invalid script borders and gutter marks, error toasts and hotkey warnings in the status bar.

### Tertiary
- **Weld Yellow** (#e9b949; light #a87908): running now, and nothing else. The shuttle in the chain and the ribbon, the doubled outline of the running card, the lit lacing cord and count of the live loop, "running" in the library row, "Running" in the status bar, the HUD lamp, the HUD's doubled edge and its countdown numeral. **Weld Tint** is the halo around the shuttle and lamp.
- **Woad Green** (#5cb892; light #2e7a5c): done and ready. The status bar's Ready lamp, success toasts, the script view's "Valid" check.

### Step threads
One colour per step category, used in the ribbon, the library's mini punch strip and the proof previews. They never mark state.
- **Mouse Thread** (#8d9bf3): click, press, release, scroll.
- **Motion Thread** (#6fb4c8): move, drag, recorded path; also the stroke of drag and path proofs.
- **Keys Thread** (#d2a879): key, key down, key up, type.
- **Time Thread** (#8a8a85): wait; also the bar in wait proofs.
- **Loop Thread** (#ebe7db, the ink colour): repeat and Run macro, both flow steps.

### Neutral
- **Indigo Cloth** (#12141f): the app ground behind the chain.
- **Deep Cloth** (#0e1019): wells and insets: fields, the ribbon, the view switch, the status bar, the script editor, proof frames.
- **Rail Cloth** (#161927): the library rail.
- **Pressboard Card** (#1d2131), **Card Hover** (#22273a), **Card Selected** (#242a44): step cards, sheets, menus, toasts and secondary buttons, in their three states.
- **Line** (#2a3045) and **Line Strong** (#3a4159): card borders and dividers; control borders, keycap edges, the resting lacing cord.
- **Bone Ink** (#ebe7db), **Ink 2** (#b1b5c4), **Ink 3** (#8a90a6): primary text and values; secondary labels; numbers, notes, meta and placeholders.
- **Hole** (#0a0c13) and **Hole Rim** (#343b52): punched and unpunched positions in the hole column.
- **On Thread** (#ffffff): text and icons on filled indigo and madder buttons, and the switch knob.

### Named Rules
**The Dye Jobs Rule.** Each dye has one job. Indigo selects and acts, madder records, stops and deletes, weld means running now, woad means done. A new surface picks its colour by the job it is doing, never for decoration.

**The Weld Is Live Rule.** If weld yellow is on screen, something is running. A static weld element anywhere teaches the user to ignore the one signal that must never be ignored.

**The Threads Are Kinds Rule.** Thread colours identify a step's category and nothing else. They never show selection, state or success.

## Typography

**Display Font:** Segoe UI Variable Display (with Segoe UI, system-ui)
**Body Font:** Segoe UI Variable Text (with Segoe UI, system-ui)
**Label/Mono Font:** Cascadia Mono (with Cascadia Code, Consolas), for script text only

**Character:** The Windows-native variable family, so the editor sits in its operating system like a tool rather than a web page. Hierarchy comes from weight, stamped numbers and keycaps, not from a size ladder inside the chain.

### Hierarchy
- **Display** (600, 30px, 1.15, -0.015em): the welcome screen's product name only.
- **Headline** (600, 24px, 1.2, -0.01em): the editable macro name in the header.
- **Title** (600, 18px, 1.3): sheet titles (Recording ready, Settings).
- **Body** (400, 14px, 1.45; 26px line in the chain): every step sentence, buttons' base size, field text. The whole chain is set at this one size.
- **Value** (600, 14px): editable tokens inside sentences, button labels, macro names in the library, strong runs in the status bar.
- **Small** (400, 13px): notes under a step, the expanded "more" line, the run estimate, toasts' secondary copy, the status bar.
- **Label** (600, 13px): the stamped step number, the Chain/Script switch, "Add a step", small buttons.
- **Caption** (400, 12px): library meta ("8 steps · runs until stopped"), script reference descriptions, Add-menu group names.
- **Count** (700, 12px): the loop count badge (×3, 2/3).
- **Keycap** (600, 12px, line-height 1; 11px when small): every key shown anywhere.
- **Code** (Cascadia Mono 400, 13px / 22px): the script editor, its gutter and the script reference; example script lines on welcome and empty-chain cards at 12 to 13px.
- **HUD numeral** (700, 34px display): the countdown in the run bar; the HUD clock uses 600 15px display.

### Named Rules
**The One Size Chain Rule.** Step sentences are all body size. Importance inside the chain is shown by weight (values at 600), by the stamped number and by keycaps, never by making a step's text larger.

**The Tabular Rule.** Numerals are tabular everywhere (set globally on body), so counters, clocks, coordinates and cycle counts hold their width while they change.

**The Mono Is Script Rule.** Cascadia Mono appears only where the user is reading or writing script text. Sentences, values and keys in the chain stay in the sans family.

## Layout

A fixed two-column desktop frame: a 272px library rail on the left and the main column on the right, with a 36px status bar spanning both at the bottom. The main column stacks the header (macro name with Record and Run on one row; Runs, speed, hotkey, estimate, undo/redo and the Chain/Script switch on a wrapping meta row), the run ribbon, then the scrolling chain or script editor. Content is inset 34px from the left and 28px from the right, with 120px of bottom padding under the chain so the last card can be scrolled clear of the floating selection bar and toasts.

The chain is a single column of cards 6px apart. Each card is a four-column grid: 26px hole column, 26px number, the flexible sentence, and a 156px proof slot at the right that swaps for the card's tool cluster on hover or focus. Loops indent their body 22px plus 34px of lacing space. Sentences wrap word by word (5px word gap, 4px row gap); at narrow widths a long sentence wraps inside the card rather than truncating.

Density is high and deliberate: library rows pack at 1px apart, controls are 28 to 36px tall, and the status bar carries run state on the left and the hotkey legend on the right.

Responsive behaviour is by subtraction, not reflow: below 980px the status bar drops its hotkey legend (Settings stays); below 1000px the welcome and empty-chain example cards stack to one column; below 1080px the script reference column is hidden. The header's meta row wraps onto two lines when it runs out of room. The HUD is a separate 380 by 76 always-on-top window with the pill inset 6px.

## Elevation & Depth

The system is flat and tonal. Depth comes from stepping between cloth tones (deep cloth wells, indigo cloth ground, rail cloth, pressboard card) and from 1px lines. Cards carry only a hairline lift. Real shadows are reserved for surfaces that float above the chain: menus, sheets, toasts, the selection bar and the HUD. The hole column is the one place the system cuts into a surface, with an inset shadow for a punched hole.

### Shadow Vocabulary
- **Card hairline** (`box-shadow: 0 1px 0 rgb(255 255 255 / 0.03) inset, 0 1px 2px rgb(3 4 10 / 0.35)`; light: `0 1px 0 rgb(255 255 255 / 0.7) inset, 0 1px 2px rgb(40 48 36 / 0.12)`): resting step cards, welcome starter cards, the active view-switch segment.
- **Pop** (`box-shadow: 0 12px 32px rgb(3 4 10 / 0.55), 0 2px 6px rgb(3 4 10 / 0.4)`; light: `0 12px 32px rgb(40 48 36 / 0.22), 0 2px 6px rgb(40 48 36 / 0.16)`): Add menu, row menu, sheets, toasts, the multi-select bar.
- **Punched hole** (`box-shadow: inset 0 1.5px 2px rgb(0 0 0 / 0.55), 0 0 0 1px var(--hole-rim)`): a punched position in the hole column.
- **Halo** (`box-shadow: 0 0 0 3px var(--weld-tint)`, or `4px` on lamps): the shuttle and status lamps; the same 3px ring in indigo tint is the field focus ring.

### Named Rules
**The Flat Chain Rule.** Nothing in the chain is lifted above its neighbours. A card shows hover, selection and running by tone, border and outline, never by a bigger shadow.

## Shapes

Gently squared corners. Controls, cards and fields use a 6px radius; keycaps, the ribbon and small inner segments use 4px; floating surfaces (sheets, menus, toasts, the selection bar) use 10px. Editable value tokens have only their top corners rounded (3px) so the underline reads as a straight rule. Circles are reserved for punched holes, lamps, the record dot and the switch knob; pills (999px) for the loop count and the switch track. The lacing cord is an open bracket with a 14px curve, open on the right, wrapping the loop's cards.

Two shapes carry state. A running card or HUD gets a 3px double outline offset from its edge. A skipped card or loop gets a dashed border or cord. The armed-hotkey mark in the library is the one deliberately irregular shape: a hand-drawn ellipse (uneven radii, rotated -4deg) around the key name.

## Components

### Buttons
Solid, compact, and labelled with their hotkey.
- **Shape:** gently squared (6px), 34px tall, 14px horizontal padding, 8px icon gap; 36px in the header's action pair.
- **Primary:** Indigo Strong fill, white 600 label (Run, Add 5 steps, Back to my macros). One per view.
- **Secondary:** Pressboard Card fill with a Line Strong border and Bone Ink label (Record, Pause, Start empty, New macro). Record carries a 10px madder dot before its label.
- **Danger:** Madder Strong fill, white label (Stop, Stop recording).
- **Quiet:** transparent, Ink 2 label; hover fills with card and lifts the label to ink (Import, Discard, selection-bar actions).
- **Small:** 28px tall, 10px padding, 13px label.
- **Hover / Active:** fills lighten (filled buttons mix 12% white in OKLab; secondary steps to Card Hover and the border to Ink 3) over 160ms; pressing nudges the button down 1px. Disabled drops to 50% opacity.
- **Hotkey keycap:** a button with a global hotkey shows it as a keycap after the label, outlined in the label's own colour.
- **Icon buttons:** 28px square, Ink 2, hover fills Card Hover; delete icons hover to madder on madder tint.

### Inline value tokens
The core editing device. Every value in a sentence is a word set at 600 with a 1.5px indigo underline and squared-off top corners. Numbers are free-typed inputs that size to their content, accept units ("250ms") and step with the arrow keys (Shift for ×10). Choices are native selects dressed as the same underlined word. An unset or optional point reads "where the mouse is" with a dashed indigo underline. Hover and focus wash the word in indigo tint; focus thickens the underline to 2px. Secondary inline actions ("or forever", "or where the mouse is") are 13px Ink 3 with a Line Strong underline, rising to ink on hover.

### Keycaps
How keys are shown everywhere: in step sentences, buttons, the status-bar legend, the HUD and welcome. 20px tall, 4px corners, a Line Strong border with a 2px bottom edge, 600 12px label on Pressboard Card. Combos join caps with an Ink 3 plus. The small size is 18px and 11px.

### Step card (signature)
A pressboard panel with a punched edge.
- **Corner Style:** 6px.
- **Background:** Pressboard Card, Line border, card hairline shadow, minimum 52px tall.
- **Hole column:** three 8px punch positions, 5px apart. The pattern encodes the step's category (mouse: top; motion: top and bottom; keys: middle; time: bottom; loop and Run macro: all three). The column is also the drag handle.
- **Number:** two-digit, stamped in Ink 3 at label weight.
- **Body:** the sentence, then an optional note in small Ink 3.
- **Proof:** a 64 by 36 preview at right: a screen frame with an indigo target ring for clicks, a motion-thread stroke for drags and paths, a time-thread bar for waits.
- **Tools:** on hover or focus the proof fades out and a cluster of icon buttons (add after, skip, duplicate, unloop, delete) fades in on a Card Hover tray.
- **States:** hover steps to Card Hover; selected takes Card Selected with an indigo border; a selected single card expands its sentence to show hold, wander and timing variation; running adds a 3px double weld outline; skipped turns transparent with a dashed border and a struck-through, 60% sentence; dragging leaves a 35% ghost and draws a 2px indigo drop line with an 8px dot.
- **Run macro:** the sentence reads Run macro “Name”, with the name as an underlined native choice token. The picker excludes cycles and chains deeper than eight macros. Deleted references say Deleted macro; forever targets explain that later steps will not run. During a call, the call card keeps the doubled weld outline and shuttle while a ground-colour count pill shows the innermost macro name and its pass (2/3 or 2/∞) in weld count type. No lacing is drawn around a call because its steps live in another saved macro.

### Lacing loop (signature)
A Line Strong cord, 2px, drawn as an open bracket from under the loop card around its body. A pill on the cord carries the count (×3, or ∞) in count type on the ground colour. While the loop runs the cord and pill turn weld and the pill shows the current pass (2/3). A skipped loop dashes its cord. An "Add a step to this loop" dashed button closes each loop body.

### Shuttle (signature)
A 4px weld bar with a weld-tint halo that rides the punched edge of the active card, moving between cards over 220ms with the exponential ease. It follows the run into and out of loops. The chain scrolls to keep the active card in view unless the user scrolled in the last three seconds. Reduced motion moves it without travel.

### Run ribbon
A 20px deep-cloth strip under the header, one thread per step in its category colour, each as wide as its step is long on a log scale. Nested threads are inset 2px; skipped threads fade to 10%. At rest threads sit at 80%; during a run, threads already passed are full strength, those ahead drop to 25%, and a 5px weld shuttle marks the current step.

### Inputs / Fields
- **Style:** Deep Cloth well, Line Strong border, 6px corners, 32px tall, 10px padding (library search, settings fields).
- **Focus:** border turns indigo with a 3px indigo-tint ring. The macro name edits in place in headline type, gaining a card fill and a 2px indigo ring on focus.
- **Error:** madder border and madder message (hotkey conflicts, invalid script lines).

### View switch and switches
- **Chain / Script switch:** a Deep Cloth segmented well with 2px padding; the on segment is a Pressboard Card with the hairline shadow and ink label.
- **Toggle switch:** a 40 by 22 pill, Line Strong off, Indigo Strong on, white 16px knob that slides 18px.

### Navigation (library rail)
Rows are a macro name at 600, a caption meta line ("8 steps · runs until stopped") and a mini punch strip of up to 18 5px thread dots. Hover fills with card; the active row takes Card Selected with an inset Line Strong ring. An armed global hotkey is a hand-circled mark at the row's right. A running macro replaces its meta with a weld dot and "running". A more-actions button appears on hover or for the active row. New macro and Import sit in the rail foot.

### Sheets, menus and toasts
- **Sheets:** native modal dialogs, 560px default, 10px corners, Pressboard Card with pop shadow, 18px title, a Card Hover footer for actions; backdrop at 55% near-black; they rise 8px and scale from 98.5% over 220ms.
- **Add menu:** a 360px popover with a search field, grouped kinds and a right-aligned example per kind; the active row is indigo tint with an indigo icon. Flow (Run macro, Loop, Wait) comes first. Once kinds have been added, a Most used group at the top holds the five added most often on this PC, most used first.
- **Toasts:** centred above the status bar, Pressboard Card with pop shadow, a leading icon (woad for success, madder for error with a madder border), an optional indigo text action (Undo).
- **Selection bar:** for multi-select, a floating toolbar (10px corners, pop shadow) centred at the bottom of the chain, with the selection count and quiet small buttons.

### Status bar
36px, Deep Cloth, small Ink 2 text. Left: a 7px lamp (woad Ready, weld Running, blinking madder Recording) and the run line (macro, cycle, clock, actions) with the state word coloured by its dye. Right: the hotkey legend as small keycaps and the settings icon.

### HUD run bar
An always-on-top, focus-free, click-through pill (dark in both themes). Running: a 10px weld lamp with halo, the macro name and pass count, the current step in plain words, the clock, and "F6 stops" as a keycap; its edge doubles in weld like the running card. Countdown: a large weld numeral and "Switch to your target window now." Recording: a blinking madder lamp, input count and a danger Stop button with its keycap. Picking a point: an indigo lamp and live coordinates. Names and step text truncate with an ellipsis.

### Script view
A Cascadia Mono editor on Deep Cloth with a line-number gutter, indigo bold keywords, Ink 3 italic comments, and a statusline beneath (woad check when valid, madder when not). A reference column of example lines sits at right on wide windows.

## Do's and Don'ts

### Do:
- **Do** write every step as a sentence and make every value an underlined token (600 weight, 1.5px indigo underline) that edits in place.
- **Do** give every step card the three-hole punch column, with the pattern set by its category.
- **Do** pick colour by job: indigo to select and act, madder to record, stop and delete, weld only while something runs, woad for done and ready.
- **Do** show state by form as well as hue: a 3px double outline for running, a dashed edge and strike-through for skipped.
- **Do** show every key as a keycap, and put the stop key on screen whenever something is running.
- **Do** keep the chain at one type size and rank with weight (400, 600, 700); keep numerals tabular.
- **Do** keep surfaces flat and tonal; use the pop shadow only for menus, sheets, toasts and the selection bar.
- **Do** animate with the 160ms or 220ms exponential ease-out (cubic-bezier(0.16, 1, 0.3, 1)) and let reduced motion zero every duration.
- **Do** restyle both themes together: every dark token has a light pressboard counterpart.

### Don't:
- **Don't** use weld yellow for anything that is not running now: not for highlights, warnings, badges or brand.
- **Don't** use thread colours for state, selection or emphasis; they name step kinds only.
- **Don't** enlarge or shrink a step's text to show importance; use weight, the stamped number or a keycap.
- **Don't** set sentences, values or keys in Cascadia Mono; mono is for script text.
- **Don't** add shadows to step cards or lift a step card on hover; tone and border carry those states.
- **Don't** turn the light theme cream or warm white; it is grey-green pressboard.
- **Don't** add a properties pane or form for a step's values; values live in the sentence, and the selected card expands to show its secondary values.
- **Don't** make stop depend on clicking: a run's stop control always carries its global hotkey.
