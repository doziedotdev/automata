---
version: 1
slug: "src-routes-page-svelte"
primary_target: "src/routes/+page.svelte"
related_targets: ["src/routes/hud/+page.svelte"]
---

## Scope

The Automata desktop app: the main editor window (`src/routes/+page.svelte`) and the always-on-top run/record HUD (`src/routes/hud/+page.svelte`). Mode: Operate.

## Audience and task

Gamers and desktop power users (and people they share macros with) building, recording, reading and running input macros, often while a game or another app is in front. Must trust what a macro will do before running it and stop it instantly.

## Direction contract

THESIS: A macro is a chain of punched cards and a loop is the lacing that ties the chain back on itself. The editor refuses the category default of a grey list, a blue accent and a properties pane: steps read as sentences on cards, loops are visibly laced, and a run is a shuttle passing down the chain.

OWN-WORLD: Dark is indigo-dyed cloth (ground #12141f), light is grey-green pressboard (not cream). Step cards are pressboard panels with a three-hole punched column that encodes the step's kind. Bone text. Indigo thread for selection and the primary action, madder red for record, stop and delete, weld yellow reserved for "running now" and nothing else, woad green for success. One family (Segoe UI Variable), the chain set at one size and ranked by weight and case, tabular numerals, keycaps for keys.

STORY: The user reads the chain like sentences, changes any underlined value in place, records new chains that arrive as readable cards, presses Run (with countdown) or F6, and watches the shuttle pass each card until it finishes or they stop it.

FIRST VIEWPORT: 272px library rail at left (search, macro rows with a mini punch strip and a hand-circled hotkey mark, New and Import). Main column: header row with the editable macro name, repeat and speed, Record (madder dot) and Run (indigo, F6 keycap). Under it the woven run ribbon and the Chain or Script switch. Then the chain of step cards, 6px apart: hole column, stamped number, sentence with editable tokens, a small proof preview at right. Loops indent behind a lacing cord carrying the iteration count. A 36px status bar shows run state and the hotkeys.

FORM: Jacquard Chain, the assigned direction (position 4 of my 7 grounded candidates). seed:b9db4ce494a85f12. Signature interaction: the shuttle. During a run a weld-yellow shuttle travels down the hole column to the active card, the card's border doubles, the loop's lacing lights and its counter ticks, and the ribbon weaves one row per action. Motion is 160-220ms exponential ease-out; reduced motion shows the states without travel.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance

Raises kept from declined challengers:
- Emission-line rail: step state reads by form as well as hue (disabled struck through, running doubled).
- Timetable rack: the chain is one type size, ranked by weight and case.
- Crouwel grid: the punch column is functional and scans down the chain.
- Monochrome product: each step pairs its sentence with a small proof preview.
- Event catalog: the library packs densely, and an armed hotkey is a hand-circled mark.

## Unresolved

None blocking. HUD layout follows the same world at 380x76.
