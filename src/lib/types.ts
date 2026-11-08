// Mirrors src-tauri/src/model.rs (step and macro shapes, snake_case fields) and the
// camelCase event payloads from lib.rs / engine.rs. Keep the two in sync.

export type MouseButton = 'left' | 'right' | 'middle' | 'x1' | 'x2';
export type Curve = 'instant' | 'linear' | 'ease' | 'human';

export interface Point {
	x: number;
	y: number;
}

/** `[ms since path start, x, y, dx, dy]` */
export type Sample = [number, number, number, number, number];

export type Action =
	| {
			kind: 'click';
			button: MouseButton;
			count: number;
			interval_ms: number;
			hold_ms: number;
			at: Point | null;
			jitter_px: number;
			jitter_ms: number;
	  }
	| { kind: 'press'; button: MouseButton; at: Point | null }
	| { kind: 'release'; button: MouseButton; at: Point | null }
	| { kind: 'move'; to: Point; relative: boolean; duration_ms: number; curve: Curve }
	| {
			kind: 'drag';
			button: MouseButton;
			from: Point | null;
			to: Point;
			duration_ms: number;
			curve: Curve;
			path?: Sample[];
			relative: boolean;
	  }
	| { kind: 'path'; samples: Sample[]; relative: boolean }
	| { kind: 'scroll'; dx: number; dy: number; at: Point | null }
	| { kind: 'key'; keys: string; count: number; interval_ms: number; hold_ms: number }
	| { kind: 'key_down'; keys: string }
	| { kind: 'key_up'; keys: string }
	| { kind: 'type'; text: string; delay_ms: number }
	| { kind: 'wait'; ms: number; jitter_ms: number }
	| { kind: 'call'; macro_id: string }
	| { kind: 'repeat'; times: number; steps: Step[] };

export type Kind = Action['kind'];
export type StepOf<K extends Kind> = Extract<Action, { kind: K }> & StepMeta;

export interface StepMeta {
	id: string;
	enabled: boolean;
	note?: string;
}

export type Step = Action & StepMeta;

export interface Macro {
	id: string;
	name: string;
	steps: Step[];
	/** 0 = until stopped */
	repeat: number;
	speed: number;
	hotkey?: string | null;
	created: number;
	updated: number;
}

export interface Settings {
	runHotkey: string;
	pauseHotkey: string;
	recordHotkey: string;
	countdownSecs: number;
	showHud: boolean;
	minimizeWhileRecording: boolean;
	recordKeepMoves: boolean;
	recordKeepWaits: boolean;
	recordMergeTyping: boolean;
	theme: 'system' | 'light' | 'dark';
	onboarded: boolean;
}

export type HotkeyAction =
	| { type: 'runToggle' }
	| { type: 'pause' }
	| { type: 'recordToggle' }
	| { type: 'macro'; id: string };

export interface HotkeyStatus {
	action: HotkeyAction;
	keys: string;
	error: string | null;
}

export interface LoopFrame {
	id: string;
	iteration: number;
	times: number;
}

export interface CallFrame {
	id: string;
	macroId: string;
	macroName: string;
	cycle: number;
	cycles: number;
}

export interface Progress {
	macroId: string;
	macroName: string;
	phase: 'countdown' | 'running' | 'paused';
	countdownMs: number;
	stepId: string | null;
	loops: LoopFrame[];
	calls: CallFrame[];
	cycle: number;
	cycles: number;
	elapsedMs: number;
	actions: number;
	warning: string | null;
}

export interface RunEnded {
	macroId: string;
	reason: 'finished' | 'stopped' | 'selfTarget' | 'error';
	message: string | null;
	elapsedMs: number;
	actions: number;
	cycles: number;
}

export interface RecordState {
	phase: 'idle' | 'countdown' | 'recording';
	countdownMs: number;
	elapsedMs: number;
	events: number;
}

export interface RecordingSummary {
	durationMs: number;
	events: number;
}

export interface RecordOptions {
	keepMoves: boolean;
	keepWaits: boolean;
	mergeTyping: boolean;
}

export interface Bootstrap {
	macros: Macro[];
	broken: string[];
	settings: Settings;
	hotkeys: HotkeyStatus[];
	version: string;
	screen: { left: number; top: number; width: number; height: number };
}

export interface Notice {
	kind: 'info' | 'error';
	message: string;
}
