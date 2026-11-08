// The one place the UI talks to the Rust side. Outside Tauri (a plain browser during
// design work) the same calls go to an in-memory mock, so every screen can be previewed.

import type {
	Bootstrap, HotkeyStatus, Macro, Notice, Point, Progress, RecordOptions, RecordState,
	RecordingSummary, RunEnded, Settings, Step
} from './types';

export const inTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

type Unlisten = () => void;

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
	if (inTauri) {
		const { invoke } = await import('@tauri-apps/api/core');
		return invoke<T>(cmd, args);
	}
	const { mock } = await import('./mock');
	return mock.invoke(cmd, args) as Promise<T>;
}

export interface Events {
	'run:started': Progress;
	'run:progress': Progress;
	'run:ended': RunEnded;
	'record:state': RecordState;
	'record:stopped': RecordingSummary;
	'pick:move': Point;
	'pick:done': Point | null;
	hotkeys: HotkeyStatus[];
	notice: Notice;
	'app:closing': null;
}

export async function on<E extends keyof Events>(event: E, handler: (payload: Events[E]) => void): Promise<Unlisten> {
	if (inTauri) {
		const { listen } = await import('@tauri-apps/api/event');
		return listen<Events[E]>(event, (e) => handler(e.payload));
	}
	const { mock } = await import('./mock');
	return mock.listen(event, handler as (p: unknown) => void);
}

export const api = {
	bootstrap: () => call<Bootstrap>('bootstrap'),
	saveMacro: (m: Macro) => call<void>('save_macro', { m }),
	deleteMacro: (id: string) => call<void>('delete_macro', { id }),
	setActiveMacro: (id: string | null) => call<void>('set_active_macro', { id }),
	runMacro: (m: Macro, countdown: boolean) => call<void>('run_macro', { m, countdown }),
	stopRun: () => call<void>('stop_run'),
	togglePause: () => call<boolean | null>('toggle_pause'),
	startRecording: (countdown: boolean) => call<void>('start_recording', { countdown }),
	stopRecording: () => call<void>('stop_recording'),
	recordingSteps: (options: RecordOptions) => call<Step[]>('recording_steps', { options }),
	discardRecording: () => call<void>('discard_recording'),
	startPick: () => call<void>('start_pick'),
	cancelPick: () => call<void>('cancel_pick'),
	saveSettings: (settings: Settings) => call<HotkeyStatus[]>('save_settings', { settings }),
	exportMacro: (path: string, m: Macro) => call<void>('export_macro', { path, m }),
	importMacro: (path: string) => call<Macro[]>('import_macro', { path }),
	canonicalKeys: (keys: string) => call<string>('canonical_keys', { keys }),
	startedMacro: () => call<Macro | null>('started_macro'),
	quit: () => call<void>('quit'),
	hudState: () => call<{ running: boolean; recording: boolean; hotkeys: HotkeyStatus[] }>('hud_state')
};

export async function chooseExportPath(name: string): Promise<string | null> {
	if (!inTauri) return null;
	const { save } = await import('@tauri-apps/plugin-dialog');
	const safe = name.replace(/[<>:"/\\|?*]+/g, ' ').trim() || 'macro';
	return save({ defaultPath: `${safe}.automata.json`, filters: [{ name: 'Automata macro', extensions: ['json'] }] });
}

export async function chooseImportPath(): Promise<string | null> {
	if (!inTauri) return null;
	const { open } = await import('@tauri-apps/plugin-dialog');
	const r = await open({ multiple: false, filters: [{ name: 'Automata macro', extensions: ['json'] }] });
	return typeof r === 'string' ? r : null;
}

export async function showMainWindow() {
	if (!inTauri) return;
	const { getCurrentWindow } = await import('@tauri-apps/api/window');
	await getCurrentWindow().show();
}
