// In-memory stand-in for the Rust backend, used only outside Tauri (browser previews
// during design work). It is deliberately simple but drives every UI state: runs with
// progress, countdowns, recordings, point picking and notices.

import type { Bootstrap, Macro, Point, Progress, RecordOptions, Settings, Step } from './types';
import { order, walk } from './steps';
import { newId } from './id';

type Handler = (payload: unknown) => void;
const handlers = new Map<string, Set<Handler>>();

function emit(event: string, payload: unknown) {
	handlers.get(event)?.forEach((h) => h(payload));
}

const now = Date.now();
const s = (step: Omit<Step, 'id' | 'enabled'> & Partial<Step>): Step => ({ id: newId(), enabled: true, ...step }) as Step;

const demo: Macro[] = [
	{
		id: 'farmloop01', name: 'Farm loop', repeat: 0, speed: 1, hotkey: 'F8', created: now - 4e6, updated: now,
		steps: [
			s({ kind: 'click', button: 'left', count: 15, interval_ms: 50, hold_ms: 0, at: { x: 1204, y: 640 }, jitter_px: 2, jitter_ms: 0 }),
			s({ kind: 'wait', ms: 15000, jitter_ms: 0 }),
			s({ kind: 'click', button: 'left', count: 15, interval_ms: 50, hold_ms: 0, at: null, jitter_px: 0, jitter_ms: 0 }),
			s({
				kind: 'repeat', times: 3, note: 'restock',
				steps: [
					s({ kind: 'drag', button: 'left', from: { x: 420, y: 300 }, to: { x: 910, y: 312 }, duration_ms: 400, curve: 'ease', relative: false }),
					s({ kind: 'key', keys: 'Ctrl+S', count: 1, interval_ms: 0, hold_ms: 0 }),
					s({ kind: 'type', text: 'gg', delay_ms: 40, enabled: false })
				]
			}),
			s({ kind: 'wait', ms: 2000, jitter_ms: 300 })
		]
	},
	{
		id: 'invsort001', name: 'Inventory sort', repeat: 1, speed: 1, created: now - 3e6, updated: now,
		steps: [
			s({ kind: 'path', relative: false, samples: Array.from({ length: 40 }, (_, i) => [i * 8, 400 + i * 12, 300 + Math.round(Math.sin(i / 5) * 40), 0, 0] as [number, number, number, number, number]) }),
			s({ kind: 'click', button: 'right', count: 1, interval_ms: 0, hold_ms: 62, at: { x: 880, y: 304 }, jitter_px: 0, jitter_ms: 0 }),
			s({ kind: 'wait', ms: 240, jitter_ms: 0 }),
			s({ kind: 'key', keys: 'Shift+E', count: 1, interval_ms: 0, hold_ms: 48 })
		]
	},
	{
		id: 'timesheet1', name: 'Fill timesheet', repeat: 1, speed: 1.5, created: now - 2e6, updated: now,
		steps: [
			s({ kind: 'click', button: 'left', count: 1, interval_ms: 0, hold_ms: 0, at: { x: 312, y: 228 }, jitter_px: 0, jitter_ms: 0 }),
			s({ kind: 'type', text: '8.0', delay_ms: 30 }),
			s({ kind: 'key', keys: 'Tab', count: 4, interval_ms: 80, hold_ms: 0 }),
			s({ kind: 'type', text: 'Sprint review notes', delay_ms: 30 }),
			s({ kind: 'key', keys: 'Ctrl+Enter', count: 1, interval_ms: 0, hold_ms: 0 })
		]
	},
	{
		id: 'afkjump001', name: 'AFK jump', repeat: 0, speed: 1, hotkey: 'F10', created: now - 1e6, updated: now,
		steps: [s({ kind: 'key', keys: 'Space', count: 1, interval_ms: 0, hold_ms: 40 }), s({ kind: 'wait', ms: 45000, jitter_ms: 5000 })]
	}
];

let settings: Settings = {
	runHotkey: 'F6', pauseHotkey: 'F7', recordHotkey: 'F9', countdownSecs: 3, showHud: true,
	minimizeWhileRecording: true, recordKeepMoves: true, recordKeepWaits: true, recordMergeTyping: true,
	theme: 'system', onboarded: true
};

const params = typeof location !== 'undefined' ? new URLSearchParams(location.search) : new URLSearchParams();
const library: Macro[] = params.has('empty') ? [] : structuredClone(demo);
// Preview switches for design review screenshots: ?firstrun ?empty ?theme=light|dark ?run ?review
if (params.has('firstrun')) settings.onboarded = false;
const themeParam = params.get('theme');
if (themeParam === 'light' || themeParam === 'dark') settings.theme = themeParam;
if (params.has('run') && library[0]) setTimeout(() => startRun(library[0], false), 300);
// ?spaces: typed text with whitespace, to show it drawn as keys.
if (params.has('spaces') && library[0]) {
	library[0].steps.splice(1, 0, s({ kind: 'type', text: '   ', delay_ms: 40 }), s({ kind: 'type', text: ' gg  wp\n', delay_ms: 40 }));
}
// ?long: a long-named macro sitting on a jittered wait, to prove the HUD truncates the name, not the stop keys (F6 or Esc; Esc or F9 ends a recording).
if (params.has('long') && library[3]) {
	library[3].name = 'Inventory sort for the weekly raid';
	library[3].steps = [library[3].steps[1]];
	setTimeout(() => startRun(library[3], false), 300);
}
if (params.has('review')) setTimeout(() => emit('record:stopped', { durationMs: 12400, events: 342 }), 300);

let timer: ReturnType<typeof setInterval> | null = null;
let paused = false;

function stopRun(reason: 'finished' | 'stopped', p: Progress) {
	if (timer) clearInterval(timer);
	timer = null;
	emit('run:ended', { macroId: p.macroId, reason, message: null, elapsedMs: p.elapsedMs, actions: p.actions, cycles: p.cycle });
}

let current: Progress | null = null;
let started: Macro | null = null;

function startRun(m: Macro, countdown: boolean) {
	// Like the engine: loops are entered, not "run", and skipped steps are never current.
	const ids: string[] = [];
	walk(m.steps, (st) => {
		if (st.kind !== 'repeat' && st.enabled) ids.push(st.id);
	});
	const p: Progress = {
		macroId: m.id, macroName: m.name, phase: countdown ? 'countdown' : 'running', countdownMs: countdown ? settings.countdownSecs * 1000 : 0,
		stepId: null, loops: [], cycle: 1, cycles: m.repeat, elapsedMs: 0, actions: 0, warning: null
	};
	current = p;
	started = m;
	paused = false;
	emit('run:started', { ...p });
	let i = 0;
	let tick = 0;
	timer = setInterval(() => {
		if (paused) {
			emit('run:progress', { ...p, phase: 'paused' });
			return;
		}
		if (p.phase === 'countdown') {
			p.countdownMs -= 100;
			if (p.countdownMs <= 0) p.phase = 'running';
			emit('run:progress', { ...p });
			return;
		}
		p.elapsedMs += 100;
		if (++tick % 6 === 0) {
			i++;
			if (i >= ids.length) {
				i = 0;
				if (m.repeat !== 0 && p.cycle >= m.repeat) return stopRun('finished', p);
				p.cycle++;
			}
		}
		p.stepId = ids[i] ?? null;
		p.actions += 3;
		const loop = m.steps.find((x) => x.kind === 'repeat' && order(x.steps).includes(p.stepId ?? ''));
		p.loops = loop && loop.kind === 'repeat' ? [{ id: loop.id, iteration: 1 + (Math.floor(tick / 12) % loop.times), times: loop.times }] : [];
		emit('run:progress', { ...p });
	}, 100);
}

let recTimer: ReturnType<typeof setInterval> | null = null;

export const mock = {
	listen(event: string, handler: Handler) {
		if (!handlers.has(event)) handlers.set(event, new Set());
		handlers.get(event)!.add(handler);
		return () => handlers.get(event)?.delete(handler);
	},

	async invoke(cmd: string, args: Record<string, unknown> = {}): Promise<unknown> {
		switch (cmd) {
			case 'bootstrap':
				return {
					macros: structuredClone(library), broken: [], settings: { ...settings }, version: '0.1.2',
					screen: { left: 0, top: 0, width: 2560, height: 1440 },
					hotkeys: [
						{ action: { type: 'runToggle' }, keys: settings.runHotkey, error: null },
						{ action: { type: 'pause' }, keys: settings.pauseHotkey, error: null },
						{ action: { type: 'recordToggle' }, keys: settings.recordHotkey, error: null }
					]
				} satisfies Bootstrap;
			case 'save_macro': {
				const m = args.m as Macro;
				const i = library.findIndex((x) => x.id === m.id);
				if (i >= 0) library[i] = structuredClone(m);
				else library.push(structuredClone(m));
				return;
			}
			case 'delete_macro':
				library.splice(library.findIndex((x) => x.id === args.id), 1);
				return;
			case 'set_active_macro':
			case 'quit':
				return;
			case 'run_macro':
				if (timer) {
					emit('notice', { kind: 'error', message: 'A macro is already running' });
					return;
				}
				startRun(args.m as Macro, args.countdown as boolean);
				return;
			case 'stop_run':
				if (current && timer) stopRun('stopped', current);
				return;
			case 'toggle_pause':
				paused = !paused;
				return paused;
			case 'start_recording': {
				let left = args.countdown ? settings.countdownSecs * 1000 : 0;
				let elapsed = 0;
				let events = 0;
				recTimer = setInterval(() => {
					if (left > 0) {
						left -= 100;
						emit('record:state', { phase: 'countdown', countdownMs: left, elapsedMs: 0, events: 0 });
					} else {
						elapsed += 100;
						events += Math.round(Math.random() * 9);
						emit('record:state', { phase: 'recording', countdownMs: 0, elapsedMs: elapsed, events });
					}
				}, 100);
				return;
			}
			case 'stop_recording':
				if (recTimer) clearInterval(recTimer);
				recTimer = null;
				emit('record:state', { phase: 'idle', countdownMs: 0, elapsedMs: 0, events: 0 });
				emit('record:stopped', { durationMs: 12400, events: 342 });
				return;
			case 'recording_steps': {
				const o = args.options as RecordOptions;
				const steps: Step[] = [];
				if (o.keepMoves) steps.push(s({ kind: 'path', relative: false, samples: Array.from({ length: 24 }, (_, i) => [i * 8, 600 + i * 9, 420 - i * 4, 0, 0] as [number, number, number, number, number]) }));
				steps.push(s({ kind: 'click', button: 'left', count: 3, interval_ms: 120, hold_ms: 40, at: { x: 812, y: 324 }, jitter_px: 0, jitter_ms: 0 }));
				steps.push(s({ kind: 'wait', ms: o.keepWaits ? 1840 : 250, jitter_ms: 0 }));
				steps.push(o.mergeTyping ? s({ kind: 'type', text: 'hello there', delay_ms: 90 }) : s({ kind: 'key', keys: 'H', count: 1, interval_ms: 0, hold_ms: 60 }));
				steps.push(s({ kind: 'key', keys: 'Ctrl+Enter', count: 1, interval_ms: 0, hold_ms: 70 }));
				return steps;
			}
			case 'discard_recording':
				return;
			case 'start_pick': {
				let n = 0;
				const t = setInterval(() => {
					n++;
					const p: Point = { x: 900 + n * 7, y: 500 + n * 3 };
					emit('pick:move', p);
					if (n === 20) {
						clearInterval(t);
						emit('pick:done', p);
					}
				}, 60);
				return;
			}
			case 'cancel_pick':
				emit('pick:done', null);
				return;
			case 'save_settings':
				settings = { ...(args.settings as Settings) };
				return [
					{ action: { type: 'runToggle' }, keys: settings.runHotkey, error: null },
					{ action: { type: 'pause' }, keys: settings.pauseHotkey, error: null },
					{ action: { type: 'recordToggle' }, keys: settings.recordHotkey, error: settings.recordHotkey === 'F12' ? 'F12 is already used by another app' : null }
				];
			case 'canonical_keys':
				return args.keys;
			case 'started_macro':
				return started;
			case 'hud_state':
				return {
					running: !!timer,
					recording: !!recTimer,
					hotkeys: [
						{ action: { type: 'runToggle' }, keys: settings.runHotkey, error: null },
						{ action: { type: 'pause' }, keys: settings.pauseHotkey, error: null },
						{ action: { type: 'recordToggle' }, keys: settings.recordHotkey, error: null }
					]
				};
			case 'export_macro':
			case 'import_macro':
				throw new Error('Import and export need the desktop app.');
		}
		throw new Error(`mock: unknown command ${cmd}`);
	}
};
