// Application state. One instance, created at startup; components read its fields and
// call its methods. Every change to a macro goes through `edit`, which records undo
// history and schedules an autosave.

import { api, chooseExportPath, chooseImportPath, inTauri, on } from './api';
import { newId } from './id';
import * as tree from './steps';
import { formatClock, plural } from './format';
import { checkName, type NameCheck } from './rename';
import { deleteError, directCallees } from './chain';
import type {
	HotkeyStatus, Kind, Macro, Point, Progress, RecordOptions, RecordState, RecordingSummary,
	RunEnded, Settings, Step
} from './types';

export interface Toast {
	id: number;
	kind: 'info' | 'error' | 'success';
	message: string;
	action?: { label: string; run: () => void };
}

export const DEFAULT_SETTINGS: Settings = {
	runHotkey: 'F6',
	pauseHotkey: 'F7',
	recordHotkey: 'F9',
	countdownSecs: 3,
	showHud: true,
	minimizeWhileRecording: true,
	recordKeepMoves: true,
	recordKeepWaits: true,
	recordMergeTyping: true,
	theme: 'system',
	onboarded: false
};

type Snapshot = Pick<Macro, 'name' | 'steps' | 'repeat' | 'speed' | 'hotkey'>;

const HISTORY_LIMIT = 200;
/** Edits with the same key closer together than this merge into one undo step. */
const MERGE_WINDOW_MS = 1200;
const SAVE_DELAY_MS = 350;
const SAVE_RETRY_MS = 3000;

class AppState {
	ready = $state(false);
	version = $state('');
	screen = $state({ left: 0, top: 0, width: 1920, height: 1080 });
	macros = $state<Macro[]>([]);
	broken = $state<string[]>([]);
	selectedId = $state<string | null>(null);
	settings = $state<Settings>({ ...DEFAULT_SETTINGS });
	hotkeys = $state<HotkeyStatus[]>([]);
	progress = $state<Progress | null>(null);
	lastRun = $state<RunEnded | null>(null);
	record = $state<RecordState>({ phase: 'idle', countdownMs: 0, elapsedMs: 0, events: 0 });
	review = $state<RecordingSummary | null>(null);
	pick = $state<{ live: Point | null } | null>(null);
	toasts = $state<Toast[]>([]);
	view = $state<'blocks' | 'script'>('blocks');
	/** Selected step ids in the editor. */
	selection = $state<string[]>([]);
	settingsOpen = $state(false);
	/** How often each step kind was added from the Add menu on this PC, for its Most used group. */
	addCounts = $state<Partial<Record<Kind, number>>>({});

	current = $derived(this.macros.find((m) => m.id === this.selectedId) ?? null);
	running = $derived(this.progress !== null);
	recording = $derived(this.record.phase !== 'idle');

	#undo = new Map<string, Snapshot[]>();
	#redo = new Map<string, Snapshot[]>();
	#lastKey: string | null = null;
	#lastTime = 0;
	#saveTimers = new Map<string, ReturnType<typeof setTimeout>>();
	#dirty = new Set<string>();
	#writing = new Map<string, Promise<void>>();
	#pendingDeletes = new Map<string, ReturnType<typeof setTimeout>>();
	#deleted = new Map<string, { m: Macro; index: number }>();
	saveStatus = $state<'saved' | 'saving' | 'error'>('saved');
	saveError = $state<string | null>(null);
	#pickResolve: ((p: Point | null) => void) | null = null;
	#toastId = 0;
	historyVersion = $state(0);

	async init() {
		const boot = await api.bootstrap();
		this.version = boot.version;
		this.screen = boot.screen;
		this.macros = boot.macros;
		this.broken = boot.broken;
		this.settings = { ...DEFAULT_SETTINGS, ...boot.settings };
		this.hotkeys = boot.hotkeys;
		const last = typeof localStorage !== 'undefined' ? safeGet('automata.selected') : null;
		this.select(this.macros.find((m) => m.id === last)?.id ?? this.macros[0]?.id ?? null);
		this.addCounts = readCounts(typeof localStorage !== 'undefined' ? safeGet('automata.addCounts') : null);

		await Promise.all([
			on('run:started', (p) => (this.progress = p)),
			on('run:progress', (p) => {
				if (this.progress) this.progress = p;
			}),
			on('run:ended', (e) => this.#runEnded(e)),
			on('record:state', (s) => (this.record = s)),
			on('record:stopped', (s) => (this.review = s)),
			on('pick:move', (p) => {
				if (this.pick) this.pick.live = p;
			}),
			on('pick:done', (p) => {
				this.pick = null;
				this.#pickResolve?.(p);
				this.#pickResolve = null;
			}),
			on('hotkeys', (h) => (this.hotkeys = h)),
			on('notice', (n) => this.toast(n.message, n.kind)),
			// The window is closing: put everything on disk, then let it go.
			on('app:closing', async () => {
				await this.flush().catch(() => {});
				await api.quit();
			})
		]);
		if (!inTauri) {
			// Preview switches for design-review screenshots (browser only).
			const q = new URLSearchParams(location.search);
			if (q.get('view') === 'script') this.view = 'script';
			if (q.has('focus')) setTimeout(() => document.querySelector<HTMLElement>('.scroller')?.focus(), 200);
		}
		if (this.broken.length) {
			this.toast(`${plural(this.broken.length, 'macro file')} could not be read and ${this.broken.length === 1 ? 'was' : 'were'} skipped: ${this.broken.join(', ')}`, 'error');
		}
		this.ready = true;
	}

	// --- library ----------------------------------------------------------------------

	select(id: string | null) {
		this.selectedId = id;
		this.selection = [];
		if (id) safeSet('automata.selected', id);
		void api.setActiveMacro(id);
	}

	createMacro(name = 'Untitled macro', steps: Step[] = []): Macro {
		const now = Date.now();
		const m: Macro = { id: newId(), name: uniqueName(name, this.macros), steps, repeat: 1, speed: 1, hotkey: null, created: now, updated: now };
		this.macros.push(m);
		this.select(m.id);
		this.#save(m.id, true);
		return this.macros[this.macros.length - 1];
	}

	duplicateMacro(id: string) {
		const src = this.macros.find((m) => m.id === id);
		if (!src) return;
		const copy = $state.snapshot(src) as Macro;
		this.createMacro(`${src.name} copy`, copy.steps.map(tree.cloneStep));
		const m = this.current!;
		m.repeat = src.repeat;
		m.speed = src.speed;
		this.#save(m.id, true);
	}

	/**
	 * Rename a macro. Returns the check result so the caller can show why a name was refused;
	 * a refused name changes nothing. Macros are stored and referenced by id (file name,
	 * hotkey, remembered selection), so only `name` changes. Undoable like any other edit.
	 */
	renameMacro(id: string, raw: string): NameCheck {
		const m = this.macros.find((x) => x.id === id);
		if (!m) return { ok: false, error: 'That macro no longer exists.' };
		const r = checkName(raw, this.macros, id);
		if (!r.ok || r.name === m.name) return r;
		if (this.selectedId !== id) this.select(id);
		this.edit((x) => (x.name = r.name));
		return r;
	}

	/** Delete with a few seconds to undo before the file is removed. */
	deleteMacro(id: string) {
		const index = this.macros.findIndex((m) => m.id === id);
		if (index < 0) return;
		const blocked = deleteError(this.macros, id);
		if (blocked) return this.toast(blocked, 'error');
		const [m] = this.macros.splice(index, 1);
		this.#deleted.set(id, { m, index });
		if (this.selectedId === id) this.select(this.macros[Math.min(index, this.macros.length - 1)]?.id ?? null);
		this.#dirty.delete(id);
		clearTimeout(this.#saveTimers.get(id));
		const timer = setTimeout(() => {
			this.#pendingDeletes.delete(id);
			void this.#deleteSaved(m, index);
		}, 6000);
		this.#pendingDeletes.set(id, timer);
		this.toast(`Deleted “${m.name}”`, 'info', {
			label: 'Undo',
			run: () => {
				clearTimeout(timer);
				this.#pendingDeletes.delete(id);
				this.#deleted.delete(id);
				this.macros.splice(index, 0, m);
				this.select(m.id);
			}
		});
	}

	async #deleteSaved(m: Macro, index: number) {
		try {
			await this.#writing.get(m.id);
			await api.deleteMacro(m.id);
		} catch (e) {
			if (!this.macros.some((x) => x.id === m.id)) this.macros.splice(Math.min(index, this.macros.length), 0, m);
			this.toast(String(e), 'error');
		}
		this.#deleted.delete(m.id);
	}

	async importMacro() {
		try {
			const path = await chooseImportPath();
			if (!path) return;
			const imported = await api.importMacro(path);
			const [m] = imported;
			if (!m) throw new Error('The file contains no macros.');
			this.macros.push(...imported);
			this.select(m.id);
			const n = imported.length - 1;
			this.toast(`Imported “${m.name}”${n ? ` and the ${plural(n, 'macro')} it runs` : ''}`, 'success');
		} catch (e) {
			this.toast(String(e), 'error');
		}
	}

	async exportMacro(id: string) {
		const m = this.macros.find((x) => x.id === id);
		if (!m) return;
		if (!inTauri) return this.toast('Export needs the desktop app.', 'error');
		try {
			const path = await chooseExportPath(m.name);
			if (!path) return;
			await this.saveAll();
			await api.exportMacro(path, $state.snapshot(m) as Macro);
			this.toast(`Exported “${m.name}”. Share the file; it opens with Import.`, 'success');
		} catch (e) {
			this.toast(String(e), 'error');
		}
	}

	// --- editing ----------------------------------------------------------------------

	/**
	 * Change the current macro. `key` names a continuous edit (typing in one field);
	 * consecutive edits with the same key merge into one undo step.
	 */
	edit(fn: (m: Macro) => void, key?: string) {
		const m = this.current;
		if (!m) return;
		const t = Date.now();
		const merge = key !== undefined && key === this.#lastKey && t - this.#lastTime < MERGE_WINDOW_MS;
		if (!merge) {
			const stack = this.#undo.get(m.id) ?? [];
			stack.push(snapshot(m));
			if (stack.length > HISTORY_LIMIT) stack.shift();
			this.#undo.set(m.id, stack);
			this.#redo.set(m.id, []);
		}
		this.#lastKey = key ?? null;
		this.#lastTime = t;
		fn(m);
		m.updated = t;
		this.historyVersion++;
		this.#save(m.id);
	}

	/** Shorthand for editing the current macro's step tree. */
	editSteps(fn: (steps: Step[]) => void, key?: string) {
		this.edit((m) => fn(m.steps), key);
	}

	/** Change fields of one step. Repeated changes to the same field merge into one undo. */
	set<S extends Step>(step: S, patch: Partial<S>, field?: string) {
		this.edit(() => Object.assign(step, patch), field ? `${step.id}:${field}` : undefined);
	}

	canUndo = $derived.by(() => {
		void this.historyVersion;
		return !!this.current && (this.#undo.get(this.current.id)?.length ?? 0) > 0;
	});
	canRedo = $derived.by(() => {
		void this.historyVersion;
		return !!this.current && (this.#redo.get(this.current.id)?.length ?? 0) > 0;
	});

	undo() {
		this.#travel(this.#undo, this.#redo);
	}

	redo() {
		this.#travel(this.#redo, this.#undo);
	}

	#travel(from: Map<string, Snapshot[]>, to: Map<string, Snapshot[]>) {
		const m = this.current;
		if (!m) return;
		const snap = from.get(m.id)?.pop();
		if (!snap) return;
		to.set(m.id, [...(to.get(m.id) ?? []), snapshot(m)]);
		Object.assign(m, structuredClone(snap));
		m.updated = Date.now();
		this.#lastKey = null;
		this.selection = this.selection.filter((id) => tree.find(m.steps, id));
		this.historyVersion++;
		this.#save(m.id);
	}

	// --- saving ---------------------------------------------------------------------------
	//
	// Edits save shortly after they stop. Every macro with unsaved changes is tracked, a
	// failed save is retried and stays visible until it succeeds, and closing the app
	// waits for everything to reach disk (see `flush`).

	#save(id: string, now = false) {
		this.#dirty.add(id);
		this.#refreshSaveStatus();
		clearTimeout(this.#saveTimers.get(id));
		if (now) void this.#write(id);
		else this.#saveTimers.set(id, setTimeout(() => void this.#write(id), SAVE_DELAY_MS));
	}

	async #write(id: string): Promise<void> {
		clearTimeout(this.#saveTimers.get(id));
		this.#saveTimers.delete(id);
		// One write per macro at a time, in order.
		await this.#writing.get(id)?.catch(() => {});
		if (!this.#dirty.has(id)) return;
		const m = this.macros.find((x) => x.id === id);
		this.#dirty.delete(id);
		if (!m) return this.#refreshSaveStatus();
		const write = api.saveMacro($state.snapshot(m) as Macro).then(
			() => {
				this.saveError = null;
			},
			(e) => {
				this.#dirty.add(id);
				const message = `Could not save “${m.name}”: ${e}`;
				if (this.saveError !== message) this.toast(message, 'error');
				this.saveError = message;
				setTimeout(() => this.#dirty.has(id) && void this.#write(id), SAVE_RETRY_MS);
			}
		);
		this.#writing.set(id, write);
		this.#refreshSaveStatus();
		await write;
		if (this.#writing.get(id) === write) this.#writing.delete(id);
		this.#refreshSaveStatus();
	}

	#refreshSaveStatus() {
		this.saveStatus = this.saveError ? 'error' : this.#dirty.size || this.#writing.size ? 'saving' : 'saved';
	}

	/** Save now whatever is pending, then carry out deletes waiting out their undo. */
	async flush() {
		await this.saveAll();
		for (const [id, timer] of this.#pendingDeletes) {
			clearTimeout(timer);
			this.#pendingDeletes.delete(id);
			const deleted = this.#deleted.get(id);
			if (deleted) await this.#deleteSaved(deleted.m, deleted.index);
		}
	}

	/**
	 * Save every unsaved edit, called macros before the macros that run them, because
	 * the backend refuses a Run macro step whose macro is not saved yet. Pending deletes
	 * keep their undo.
	 */
	async saveAll() {
		const visited = new Set<string>();
		const save = async (id: string): Promise<void> => {
			if (visited.has(id)) return;
			visited.add(id);
			const m = this.macros.find((x) => x.id === id);
			if (m) for (const target of directCallees(m.steps)) await save(target);
			if (this.#dirty.has(id)) await this.#write(id);
		};
		for (const id of this.#dirty) await save(id);
		await Promise.all([...this.#writing.values()].map((p) => p.catch(() => {})));
		if (this.#dirty.size) throw new Error(this.saveError ?? 'Some macros have not been saved yet.');
	}

	retrySaves() {
		this.saveError = null;
		for (const m of this.macros) this.#dirty.add(m.id);
		void this.flush().catch((e) => this.toast(String(e), 'error'));
	}

	// --- running ----------------------------------------------------------------------

	async run(countdown = true) {
		const m = this.current;
		if (!m || this.running || this.recording) return;
		if (!tree.count(m.steps)) return this.toast('Add a step first: press A, or Record.', 'info');
		try {
			await this.saveAll();
			await api.runMacro($state.snapshot(m) as Macro, countdown && this.settings.countdownSecs > 0);
		} catch (e) { this.toast(String(e), 'error'); }
	}

	stop() {
		void api.stopRun();
	}

	togglePause() {
		void api.togglePause();
	}

	#runEnded(e: RunEnded) {
		this.progress = null;
		this.lastRun = e;
		const summary = `${plural(e.actions, 'action')} in ${formatClock(e.elapsedMs)}`;
		if (e.reason === 'finished') this.toast(`Finished · ${summary}`, 'success');
		else if (e.reason === 'stopped') this.toast(`Stopped · ${summary}`, 'info');
		else this.toast(e.message ?? 'The run stopped with an error.', 'error');
	}

	// --- recording ----------------------------------------------------------------------

	async startRecording() {
		if (this.running || this.recording) return;
		try {
			await api.startRecording(this.settings.countdownSecs > 0);
		} catch (e) {
			this.toast(String(e), 'error');
		}
	}

	stopRecording() {
		void api.stopRecording();
	}

	async previewRecording(options: RecordOptions): Promise<Step[]> {
		return api.recordingSteps(options);
	}

	async insertRecording(options: RecordOptions) {
		const steps = await api.recordingSteps(options);
		this.settings.recordKeepMoves = options.keepMoves;
		this.settings.recordKeepWaits = options.keepWaits;
		this.settings.recordMergeTyping = options.mergeTyping;
		this.review = null;
		if (!steps.length) return this.toast('The recording had no clicks or keys to insert.', 'info');
		if (!this.current) {
			this.createMacro(`Recording ${new Date().toLocaleDateString(undefined, { month: 'short', day: 'numeric' })}`);
		}
		const anchor = this.selection.at(-1) ?? null;
		this.editSteps((s) => tree.insertAfter(s, anchor, steps));
		this.selection = steps.map((s) => s.id);
		this.toast(`Inserted ${plural(steps.length, 'step')} from the recording`, 'success');
	}

	noteAdded(kind: Kind) {
		this.addCounts[kind] = (this.addCounts[kind] ?? 0) + 1;
		safeSet('automata.addCounts', JSON.stringify(this.addCounts));
	}

	discardRecording() {
		this.review = null;
		void api.discardRecording();
	}

	// --- picking a point on screen ------------------------------------------------------

	pickPoint(): Promise<Point | null> {
		if (this.pick) return Promise.resolve(null);
		this.pick = { live: null };
		return new Promise((resolve) => {
			this.#pickResolve = resolve;
			api.startPick().catch((e) => {
				this.pick = null;
				this.#pickResolve = null;
				this.toast(String(e), 'error');
				resolve(null);
			});
		});
	}

	// --- settings and feedback ------------------------------------------------------------

	async saveSettings(patch: Partial<Settings>) {
		const next = { ...$state.snapshot(this.settings), ...patch } as Settings;
		this.settings = next;
		try {
			this.hotkeys = await api.saveSettings(next);
		} catch (e) {
			this.toast(String(e), 'error');
		}
	}

	hotkeyFor(type: 'runToggle' | 'pause' | 'recordToggle'): HotkeyStatus | undefined {
		return this.hotkeys.find((h) => h.action.type === type);
	}

	toast(message: string, kind: Toast['kind'] = 'info', action?: Toast['action']) {
		const id = ++this.#toastId;
		this.toasts.push({ id, kind, message, action });
		if (this.toasts.length > 4) this.toasts.shift();
		setTimeout(() => this.dismiss(id), kind === 'error' ? 9000 : action ? 6500 : 4000);
	}

	dismiss(id: number) {
		const i = this.toasts.findIndex((t) => t.id === id);
		if (i >= 0) this.toasts.splice(i, 1);
	}
}

function snapshot(m: Macro): Snapshot {
	const s = $state.snapshot(m) as Macro;
	return { name: s.name, steps: s.steps, repeat: s.repeat, speed: s.speed, hotkey: s.hotkey };
}

function uniqueName(base: string, macros: Macro[]): string {
	const names = new Set(macros.map((m) => m.name.trim().toLowerCase()));
	if (!names.has(base.trim().toLowerCase())) return base;
	for (let i = 2; ; i++) if (!names.has(`${base} ${i}`.toLowerCase())) return `${base} ${i}`;
}

/** Stored add counts, ignoring anything that is not a plain count. */
function readCounts(raw: string | null): Partial<Record<Kind, number>> {
	try {
		const parsed: unknown = JSON.parse(raw ?? '{}');
		if (!parsed || typeof parsed !== 'object') return {};
		return Object.fromEntries(Object.entries(parsed).filter(([, n]) => Number.isFinite(n) && (n as number) > 0)) as Partial<Record<Kind, number>>;
	} catch {
		return {};
	}
}

function safeGet(key: string): string | null {
	try {
		return localStorage.getItem(key);
	} catch {
		return null;
	}
}

function safeSet(key: string, value: string) {
	try {
		localStorage.setItem(key, value);
	} catch {
		/* storage unavailable: selection just isn't remembered */
	}
}

export const app = new AppState();
