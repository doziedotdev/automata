// The text form of a macro, kept in sync with the block editor.
//
// It reads the way people describe automation out loud, so the sentence
// "click 15x wait 15 secs click 15x" is a valid program. A statement ends at a newline,
// a semicolon or comma, or where the next command begins. Loops use braces:
//
//   repeat 10x {
//     right click 15x every 50ms at 1204, 640
//     wait 15s ±2s
//     press ctrl+s
//     type "gg" every 40ms
//   }
//
// Recorded movement cannot be typed, so it prints as a reference to the existing step
// (`path #id (84 points, 1.2s)`) that survives edits around it.

import type { Action, Curve, Macro, MouseButton, Point, Sample, Step } from './types';
import { parseCombo } from './keys';
import { newId } from './id';
import { formatMs } from './format';

export interface ScriptError {
	line: number;
	col: number;
	message: string;
}

export type ParseResult = { ok: true; steps: Step[] } | { ok: false; error: ScriptError };

const COMMANDS = new Set([
	'click', 'doubleclick', 'double', 'press', 'release', 'mousedown', 'mouseup', 'move', 'drag',
	'path', 'scroll', 'key', 'keydown', 'keyup', 'hold', 'type', 'wait', 'sleep', 'delay',
	'repeat', 'loop', 'forever', 'skip', 'run'
]);
const BUTTONS = new Set<string>(['left', 'right', 'middle', 'x1', 'x2']);
const CURVES = new Set<string>(['instant', 'linear', 'ease', 'human']);
/** Rate for "click 15x" / "press space 3x" when no interval is written. */
const DEFAULT_INTERVAL_MS = 100;

const UNITS: Record<string, number> = {
	ms: 1, msec: 1, msecs: 1, millisecond: 1, milliseconds: 1,
	s: 1000, sec: 1000, secs: 1000, second: 1000, seconds: 1000,
	m: 60_000, min: 60_000, mins: 60_000, minute: 60_000, minutes: 60_000,
	h: 3_600_000, hr: 3_600_000, hrs: 3_600_000, hour: 3_600_000, hours: 3_600_000
};

class Fail extends Error {
	constructor(
		public pos: number,
		message: string
	) {
		super(message);
	}
}

type Prev = { byId: Map<string, Step>; byLine: Map<string, string[]> };

class Parser {
	pos = 0;
	constructor(
		private src: string,
		private prev: Prev,
		private library: Macro[]
	) {}

	// --- scanning -------------------------------------------------------------------

	/** Spaces and tabs only: everything inside one statement stays on one line. */
	private skipInline() {
		while (this.pos < this.src.length && ' \t\r'.includes(this.src[this.pos])) this.pos++;
	}

	/** Between statements: whitespace, separators and whole-line comments. */
	private skipTrivia() {
		for (;;) {
			const c = this.src[this.pos];
			if (c !== undefined && ' \t\r\n;,'.includes(c)) this.pos++;
			else if (c === '/' && this.src[this.pos + 1] === '/') {
				while (this.pos < this.src.length && this.src[this.pos] !== '\n') this.pos++;
			} else return;
		}
	}

	private rest(): string {
		return this.src.slice(this.pos);
	}

	private peekWord(): string | null {
		this.skipInline();
		const m = /^[A-Za-z_][A-Za-z0-9_]*/.exec(this.rest());
		return m ? m[0].toLowerCase() : null;
	}

	private accept(w: string): boolean {
		if (this.peekWord() === w) {
			this.pos += w.length;
			return true;
		}
		return false;
	}

	private number(what: string): number {
		this.skipInline();
		const m = /^-?\d+(\.\d+)?/.exec(this.rest());
		if (!m) throw new Fail(this.pos, `Expected ${what}`);
		this.pos += m[0].length;
		return parseFloat(m[0]);
	}

	private peekNumber(): boolean {
		this.skipInline();
		return /^-?\d/.test(this.rest());
	}

	private unit(): number | null {
		this.skipInline();
		const m = /^[A-Za-z]+/.exec(this.rest());
		const unit = m ? UNITS[m[0].toLowerCase()] : undefined;
		if (!m || unit === undefined) return null;
		this.pos += m[0].length;
		return unit;
	}

	private duration(what = 'a duration such as 50ms or 15s'): number {
		const start = this.pos;
		const n = this.number(what);
		const unit = this.unit();
		if (unit === null) throw new Fail(start, `Add a unit to ${n}: ${n}s or ${n}ms`);
		return Math.max(0, Math.round(n * unit));
	}

	/** `15x`, `x15`, `×15`, `15 times`, a bare `15`, `once`, `twice`. */
	private count(): number | null {
		this.skipInline();
		const rest = this.rest();
		const m =
			/^(\d+)\s*[x×](?![A-Za-z0-9])/i.exec(rest) ??
			/^[x×](\d+)/i.exec(rest) ??
			/^(\d+)\s*times?\b/i.exec(rest) ??
			/^(\d+)(?![\d.]|\s*,|[A-Za-z])/.exec(rest);
		if (m) {
			this.pos += m[0].length;
			return +m[1];
		}
		if (this.accept('once')) return 1;
		if (this.accept('twice')) return 2;
		return null;
	}

	private point(): Point {
		this.skipInline();
		const paren = this.src[this.pos] === '(';
		if (paren) this.pos++;
		const x = this.number('a position such as 1204, 640');
		this.skipInline();
		if (this.src[this.pos] !== ',') throw new Fail(this.pos, 'Write positions as X, Y (for example 1204, 640)');
		this.pos++;
		const y = this.number('the Y of the position');
		if (paren) {
			this.skipInline();
			if (this.src[this.pos] !== ')') throw new Fail(this.pos, 'Missing ) after the position');
			this.pos++;
		}
		return { x: Math.round(x), y: Math.round(y) };
	}

	/** A key combo is everything up to the next space: `ctrl+shift+s`. */
	private combo(): string {
		this.skipInline();
		const start = this.pos;
		while (this.pos < this.src.length && !/[\s}]/.test(this.src[this.pos])) this.pos++;
		let raw = this.src.slice(start, this.pos);
		while (raw.length > 1 && (raw.endsWith(';') || raw.endsWith(','))) {
			raw = raw.slice(0, -1);
			this.pos--;
		}
		if (!raw) throw new Fail(start, 'Which key? For example press ctrl+s or press space');
		const r = parseCombo(raw);
		if (!r.ok) throw new Fail(start, r.error);
		return r.combo;
	}

	private string(): string {
		this.skipInline();
		const q = this.src[this.pos];
		if (q !== '"' && q !== "'") throw new Fail(this.pos, 'Put the text in quotes: type "hello"');
		const start = this.pos++;
		let out = '';
		while (this.pos < this.src.length && this.src[this.pos] !== q && this.src[this.pos] !== '\n') {
			let c = this.src[this.pos++];
			if (c === '\\') {
				const e = this.src[this.pos++];
				c = e === 'n' ? '\n' : e === 't' ? '\t' : (e ?? '');
			}
			out += c;
		}
		if (this.src[this.pos] !== q) throw new Fail(start, 'This text is missing its closing quote');
		this.pos++;
		return out;
	}

	private ref(): Step {
		this.skipInline();
		const start = this.pos;
		const m = /^#([a-z0-9_-]+)/i.exec(this.rest());
		if (!m) throw new Fail(this.pos, 'Recorded movement is referenced as #id');
		this.pos += m[0].length;
		const step = this.prev.byId.get(m[1]);
		if (!step || (step.kind !== 'path' && !(step.kind === 'drag' && step.path?.length))) {
			throw new Fail(start, `There is no recorded movement #${m[1]}. Record it again, or delete this line.`);
		}
		// Skip the "(84 points, 1.2s)" summary the printer adds.
		this.skipInline();
		if (this.src[this.pos] === '(') {
			const close = this.src.indexOf(')', this.pos);
			const nl = this.src.indexOf('\n', this.pos);
			if (close > 0 && (nl < 0 || close < nl)) this.pos = close + 1;
		}
		return step;
	}

	/** A button word that starts the next statement ("right click") is not ours. */
	private peekButton(): MouseButton | null {
		const w = this.peekWord();
		if (!w || !BUTTONS.has(w)) return null;
		const after = this.src.slice(this.pos + w.length);
		if (/^[ \t]+click\b/i.test(after)) return null;
		return w as MouseButton;
	}

	private optionalButton(fallback: MouseButton = 'left'): MouseButton {
		const b = this.peekButton();
		if (b) {
			this.pos += b.length;
			return b;
		}
		return fallback;
	}

	/** `±20ms` or `+-20ms` */
	private plusMinus(): number | null {
		this.skipInline();
		if (this.src.startsWith('±', this.pos)) {
			this.pos += 1;
			return this.duration();
		}
		if (this.src.startsWith('+-', this.pos)) {
			this.pos += 2;
			return this.duration();
		}
		return null;
	}

	/** End of statement: end of line or input, a separator, `}`, a note, or a new command. */
	private atEnd(): boolean {
		this.skipInline();
		const c = this.src[this.pos];
		if (c === undefined || '\n;,}'.includes(c) || this.src.startsWith('//', this.pos)) return true;
		const w = this.peekWord();
		if (w && COMMANDS.has(w)) return true;
		// "right click" starting the next statement
		return !!w && BUTTONS.has(w) && /^[ \t]+click\b/i.test(this.src.slice(this.pos + w.length));
	}

	private end(context: string) {
		if (this.atEnd()) return;
		const w = this.peekWord();
		const shown = w ?? this.src.slice(this.pos, this.pos + 1);
		throw new Fail(this.pos, `"${shown}" doesn't belong in ${context}`);
	}

	private trailingNote(): string | undefined {
		this.skipInline();
		if (!this.src.startsWith('//', this.pos)) return undefined;
		const nl = this.src.indexOf('\n', this.pos);
		const text = this.src.slice(this.pos + 2, nl < 0 ? undefined : nl).trim();
		this.pos = nl < 0 ? this.src.length : nl;
		return text || undefined;
	}

	// --- grammar --------------------------------------------------------------------

	block(open: number | null): Step[] {
		const steps: Step[] = [];
		for (;;) {
			this.skipTrivia();
			if (this.pos >= this.src.length) {
				if (open !== null) throw new Fail(open, 'This repeat is missing its closing }');
				return steps;
			}
			if (this.src[this.pos] === '}') {
				if (open === null) throw new Fail(this.pos, 'There is no repeat for this } to close');
				this.pos++;
				return steps;
			}
			steps.push(this.statement());
		}
	}

	private idFor(step: Step): string {
		return this.prev.byLine.get(printHead({ ...step, id: '' } as Step, this.library))?.shift() ?? newId();
	}

	private finish(action: Action, enabled: boolean, existingId?: string): Step {
		const note = this.trailingNote();
		const step = { ...action, enabled, ...(note ? { note } : {}) } as Step;
		return { ...step, id: existingId ?? this.idFor({ ...step, id: '' } as Step) } as Step;
	}

	private statement(): Step {
		const start = this.pos;
		const enabled = !this.accept('skip');
		let w = this.peekWord();
		let button: MouseButton | null = null;
		let double = false;
		if (w === 'double') {
			this.pos += w.length;
			double = true;
			w = this.peekWord();
		}
		if (w && BUTTONS.has(w) && /^[ \t]+click\b/i.test(this.src.slice(this.pos + w.length))) {
			button = w as MouseButton;
			this.pos += w.length;
			w = this.peekWord();
		}
		if (!w || !COMMANDS.has(w) || w === 'skip' || w === 'double') {
			const shown = w ?? this.src.slice(this.pos, this.pos + 1);
			throw new Fail(this.pos, `Unknown command "${shown}". Try click, wait, press, type, move, drag, scroll or repeat.`);
		}
		this.pos += w.length;
		if (double && w !== 'click') throw new Fail(start, 'Only clicks can be double: double click');

		switch (w) {
			case 'click':
			case 'doubleclick':
				return this.click(button, double || w === 'doubleclick', enabled);
			case 'press':
			case 'release': {
				// "press ctrl+s" is a key press; "press right at 10, 10" holds a mouse button.
				const next = this.peekWord();
				const mouse = this.atEnd() || (next !== null && (BUTTONS.has(next) || next === 'at'));
				if (!mouse) return w === 'press' ? this.key(enabled) : this.keyEdge('key_up', enabled);
				return this.mouseEdge(w, enabled);
			}
			case 'mousedown':
				return this.mouseEdge('press', enabled);
			case 'mouseup':
				return this.mouseEdge('release', enabled);
			case 'move': {
				const relative = this.accept('by');
				if (!relative) this.accept('to');
				const to = this.point();
				let duration_ms = 0;
				let curve: Curve = 'ease';
				let curveGiven = false;
				for (;;) {
					if (this.accept('over') || this.accept('in')) duration_ms = this.duration();
					else {
						const c = this.peekWord();
						if (!c || !CURVES.has(c)) break;
						this.pos += c.length;
						curve = c as Curve;
						curveGiven = true;
					}
				}
				if (duration_ms === 0 && !curveGiven) curve = 'instant';
				this.end('a move');
				return this.finish({ kind: 'move', to, relative, duration_ms, curve }, enabled);
			}
			case 'drag':
				return this.drag(enabled);
			case 'path': {
				const ref = this.ref() as Extract<Step, { kind: 'path' }>;
				this.end('a path');
				return this.finish({ kind: 'path', samples: ref.samples, relative: ref.relative }, enabled, ref.id);
			}
			case 'scroll': {
				const dir = this.peekWord();
				let sign = 1;
				let horizontal = false;
				if (dir === 'up' || dir === 'down' || dir === 'left' || dir === 'right') {
					this.pos += dir.length;
					sign = dir === 'up' || dir === 'left' ? -1 : 1;
					horizontal = dir === 'left' || dir === 'right';
				}
				const n = this.peekNumber() ? Math.round(this.number('how many notches')) : 1;
				if (!this.accept('notches') && !this.accept('notch')) this.accept('times');
				let at: Point | null = null;
				if (this.accept('at')) at = this.point();
				this.end('a scroll');
				return this.finish({ kind: 'scroll', dx: horizontal ? sign * n : 0, dy: horizontal ? 0 : sign * n, at }, enabled);
			}
			case 'key':
				return this.key(enabled);
			case 'hold': {
				const keys = this.combo();
				if (!this.accept('for')) throw new Fail(this.pos, `Say how long to hold it: hold ${keys} for 2s`);
				const hold_ms = this.duration();
				this.end('a hold');
				return this.finish({ kind: 'key', keys, count: 1, interval_ms: 0, hold_ms }, enabled);
			}
			case 'keydown':
				return this.keyEdge('key_down', enabled);
			case 'keyup':
				return this.keyEdge('key_up', enabled);
			case 'type': {
				const text = this.string();
				let delay_ms = 0;
				if (this.accept('every')) delay_ms = this.duration();
				this.end('a type');
				return this.finish({ kind: 'type', text, delay_ms }, enabled);
			}
			case 'run': {
				this.accept('macro');
				const start = this.pos;
				const name = this.string();
				const target = this.library.find((m) => m.name.toLowerCase() === name.toLowerCase());
				if (!target) throw new Fail(start, `Unknown macro “${name}”. Pick a saved macro name.`);
				this.end('a macro call');
				return this.finish({ kind: 'call', macro_id: target.id }, enabled);
			}
			case 'wait':
			case 'sleep':
			case 'delay':
				return this.wait(enabled);
			case 'repeat':
			case 'loop':
			case 'forever':
				return this.repeat(w, enabled);
		}
		throw new Fail(start, `Unknown command "${w}"`);
	}

	private mouseEdge(kind: 'press' | 'release', enabled: boolean): Step {
		const button = this.optionalButton();
		let at: Point | null = null;
		if (this.accept('at')) at = this.point();
		this.end(kind === 'press' ? 'a mouse press' : 'a mouse release');
		return this.finish({ kind, button, at }, enabled);
	}

	private keyEdge(kind: 'key_down' | 'key_up', enabled: boolean): Step {
		const keys = this.combo();
		this.end(kind === 'key_down' ? 'a key down' : 'a key up');
		return this.finish({ kind, keys }, enabled);
	}

	private key(enabled: boolean): Step {
		const keys = this.combo();
		let count = 1;
		let interval_ms = 0;
		let hold_ms = 0;
		let intervalGiven = false;
		for (;;) {
			const c = this.count();
			if (c !== null) count = c;
			else if (this.accept('every')) {
				interval_ms = this.duration();
				intervalGiven = true;
			} else if (this.accept('hold') || this.accept('for')) hold_ms = this.duration();
			else break;
		}
		if (count > 1 && !intervalGiven) interval_ms = DEFAULT_INTERVAL_MS;
		this.end('a key press');
		return this.finish({ kind: 'key', keys, count, interval_ms, hold_ms }, enabled);
	}

	private wait(enabled: boolean): Step {
		this.accept('for');
		const start = this.pos;
		// "wait 1-3s" and "wait 1s to 3s" wait a random time in that range.
		const range = /^[ \t]*(\d+(?:\.\d+)?)[ \t]*([A-Za-z]*)[ \t]*(?:-|to\b)[ \t]*(\d+(?:\.\d+)?)[ \t]*([A-Za-z]+)/.exec(this.rest());
		let ms: number;
		let jitter_ms = 0;
		const hiUnit = range ? UNITS[range[4].toLowerCase()] : undefined;
		const loUnit = range && range[2] ? UNITS[range[2].toLowerCase()] : hiUnit;
		if (range && hiUnit !== undefined && loUnit !== undefined) {
			const lo = +range[1] * loUnit;
			const hi = +range[3] * hiUnit;
			if (hi < lo) throw new Fail(start, 'Write the range low to high: wait 1-3s');
			this.pos += range[0].length;
			ms = Math.round((lo + hi) / 2);
			jitter_ms = Math.round((hi - lo) / 2);
		} else {
			ms = this.duration();
		}
		const pm = this.plusMinus();
		if (pm !== null) jitter_ms = pm;
		else if (this.accept('jitter')) jitter_ms = this.duration();
		this.end('a wait');
		return this.finish({ kind: 'wait', ms, jitter_ms }, enabled);
	}

	private repeat(w: string, enabled: boolean): Step {
		let times = 0;
		if (w === 'repeat') {
			if (this.accept('forever')) times = 0;
			else if (this.accept('until')) {
				if (!this.accept('stopped')) throw new Fail(this.pos, 'Did you mean repeat until stopped { … }?');
			} else {
				const c = this.count();
				if (c === null) throw new Fail(this.pos, 'How many times? repeat 3x { … } or repeat forever { … }');
				times = c;
			}
		}
		this.skipTrivia();
		if (this.src[this.pos] !== '{') throw new Fail(this.pos, 'Add { after the repeat to start the loop, and } to end it');
		const open = this.pos++;
		const note = this.trailingNote();
		const steps = this.block(open);
		const head = { kind: 'repeat', times, steps, enabled, ...(note ? { note } : {}) } as Step;
		return { ...head, id: this.idFor(head) } as Step;
	}

	private click(prefix: MouseButton | null, double: boolean, enabled: boolean): Step {
		let button: MouseButton = prefix ?? 'left';
		let count = 1;
		let interval_ms = 0;
		let hold_ms = 0;
		let at: Point | null = null;
		let jitter_px = 0;
		let jitter_ms = 0;
		let intervalGiven = false;
		for (;;) {
			const b = this.peekButton();
			if (b) {
				this.pos += b.length;
				button = b;
				continue;
			}
			const c = this.count();
			if (c !== null) {
				count = c;
				continue;
			}
			if (this.accept('every')) {
				interval_ms = this.duration();
				intervalGiven = true;
			} else if (/^[ \t]*hold[ \t]+\d/i.test(this.rest())) {
				this.accept('hold');
				hold_ms = this.duration();
			} else if (this.accept('at')) at = this.point();
			else if (this.accept('jitter')) {
				const n = this.number('a jitter such as 3px or 20ms');
				if (/^[ \t]*px\b/i.test(this.rest())) {
					this.skipInline();
					this.pos += 2;
					jitter_px = Math.round(n);
				} else {
					const unit = this.unit();
					if (unit === null) throw new Fail(this.pos, 'Jitter takes px (position) or a time such as 20ms');
					jitter_ms = Math.round(n * unit);
				}
			} else {
				const pm = this.plusMinus();
				if (pm === null) break;
				jitter_ms = pm;
			}
		}
		if (double) count *= 2;
		// "click 15x" with no interval means a steady, countable rate, not 15 clicks in the
		// same instant (which many apps drop). Write "every 0ms" for as fast as possible.
		if (count > 1 && !intervalGiven) interval_ms = double && count === 2 ? 100 : DEFAULT_INTERVAL_MS;
		this.end('a click');
		return this.finish({ kind: 'click', button, count, interval_ms, hold_ms, at, jitter_px, jitter_ms }, enabled);
	}

	private drag(enabled: boolean): Step {
		const button = this.optionalButton();
		let from: Point | null = null;
		let to: Point | null = null;
		let relative = false;
		let duration_ms = 0;
		let curve: Curve = 'ease';
		let recorded: Extract<Step, { kind: 'drag' }> | null = null;
		for (;;) {
			if (this.accept('from')) from = this.point();
			else if (this.accept('to')) to = this.point();
			else if (this.accept('by')) {
				to = this.point();
				relative = true;
			} else if (this.accept('over') || this.accept('in')) duration_ms = this.duration();
			else if (this.accept('recorded')) recorded = this.ref() as Extract<Step, { kind: 'drag' }>;
			else {
				const c = this.peekWord();
				if (!c || !CURVES.has(c)) break;
				this.pos += c.length;
				curve = c as Curve;
			}
		}
		if (!to) throw new Fail(this.pos, 'Where to? drag from 100, 200 to 400, 200');
		this.end('a drag');
		const action: Action = {
			kind: 'drag',
			button,
			from: relative ? null : from,
			to,
			duration_ms,
			curve,
			relative: recorded ? recorded.relative : relative,
			...(recorded?.path?.length ? { path: recorded.path } : {})
		};
		return this.finish(action, enabled, recorded?.id);
	}
}

function flatten(steps: Step[], out: Step[] = []): Step[] {
	for (const s of steps) {
		out.push(s);
		if (s.kind === 'repeat') flatten(s.steps, out);
	}
	return out;
}

function lineCol(src: string, pos: number): { line: number; col: number } {
	const before = src.slice(0, pos);
	return { line: before.split('\n').length, col: pos - before.lastIndexOf('\n') };
}

/**
 * Parse a script. `previous` is the macro's current steps: unchanged lines keep their
 * step ids (so selection and undo stay stable) and `#id` references resolve against it.
 */
export function parseScript(src: string, previous: Step[] = [], library: Macro[] = []): ParseResult {
	const all = flatten(previous);
	const byLine = new Map<string, string[]>();
	for (const s of all) {
		const key = printHead({ ...s, id: '' } as Step, library);
		byLine.set(key, [...(byLine.get(key) ?? []), s.id]);
	}
	const parser = new Parser(src, { byId: new Map(all.map((s) => [s.id, s])), byLine }, library);
	try {
		return { ok: true, steps: parser.block(null) };
	} catch (e) {
		if (e instanceof Fail) return { ok: false, error: { ...lineCol(src, e.pos), message: e.message } };
		throw e;
	}
}

// --- printing -----------------------------------------------------------------------

const fmtPoint = (p: Point) => `${p.x}, ${p.y}`;

function samplesSummary(samples: Sample[]): string {
	const span = samples.length ? samples[samples.length - 1][0] - samples[0][0] : 0;
	return `(${samples.length} points, ${formatMs(span)})`;
}

/** One step's own line: no children, note or skip prefix. */
export function printHead(s: Step, library: Macro[] = []): string {
	switch (s.kind) {
		case 'click': {
			const parts = [s.button === 'left' ? 'click' : `${s.button} click`];
			if (s.count !== 1) parts.push(`${s.count}x`);
			if (s.count > 1) parts.push(`every ${formatMs(s.interval_ms)}`);
			if (s.hold_ms > 0) parts.push(`hold ${formatMs(s.hold_ms)}`);
			if (s.at) parts.push(`at ${fmtPoint(s.at)}`);
			if (s.jitter_px > 0) parts.push(`jitter ${s.jitter_px}px`);
			if (s.jitter_ms > 0) parts.push(`±${formatMs(s.jitter_ms)}`);
			return parts.join(' ');
		}
		case 'press':
		case 'release':
			return [s.kind === 'press' ? 'mousedown' : 'mouseup', s.button !== 'left' ? s.button : '', s.at ? `at ${fmtPoint(s.at)}` : '']
				.filter(Boolean)
				.join(' ');
		case 'move': {
			const parts = ['move', s.relative ? 'by' : 'to', fmtPoint(s.to)];
			if (s.duration_ms > 0) parts.push(`over ${formatMs(s.duration_ms)}`);
			if (s.duration_ms > 0 && (s.curve === 'linear' || s.curve === 'human')) parts.push(s.curve);
			return parts.join(' ');
		}
		case 'drag': {
			const parts = ['drag'];
			if (s.button !== 'left') parts.push(s.button);
			if (s.relative) parts.push(`by ${fmtPoint(s.to)}`);
			else {
				if (s.from) parts.push(`from ${fmtPoint(s.from)}`);
				parts.push(`to ${fmtPoint(s.to)}`);
			}
			if (s.duration_ms > 0) parts.push(`over ${formatMs(s.duration_ms)}`);
			if (s.curve !== 'ease') parts.push(s.curve);
			if (s.path?.length) parts.push(s.id ? `recorded #${s.id} ${samplesSummary(s.path)}` : `recorded ${samplesSummary(s.path)}`);
			return parts.join(' ');
		}
		case 'path':
			return s.id ? `path #${s.id} ${samplesSummary(s.samples)}` : `path ${samplesSummary(s.samples)}`;
		case 'scroll': {
			const parts = ['scroll'];
			if (s.dx !== 0 && s.dy === 0) parts.push(s.dx < 0 ? 'left' : 'right', `${Math.abs(s.dx)}`);
			else parts.push(s.dy < 0 ? 'up' : 'down', `${Math.abs(s.dy) || 1}`);
			if (s.at) parts.push(`at ${fmtPoint(s.at)}`);
			return parts.join(' ');
		}
		case 'key': {
			const parts = ['press', s.keys];
			if (s.count !== 1) parts.push(`${s.count}x`);
			if (s.count > 1) parts.push(`every ${formatMs(s.interval_ms)}`);
			if (s.hold_ms > 0) parts.push(`hold ${formatMs(s.hold_ms)}`);
			return parts.join(' ');
		}
		case 'key_down':
			return `keydown ${s.keys}`;
		case 'key_up':
			return `keyup ${s.keys}`;
		case 'type': {
			const text = s.text.replace(/\\/g, '\\\\').replace(/"/g, '\\"').replace(/\n/g, '\\n').replace(/\t/g, '\\t');
			return `type "${text}"` + (s.delay_ms > 0 ? ` every ${formatMs(s.delay_ms)}` : '');
		}
		case 'wait':
			return `wait ${formatMs(s.ms)}` + (s.jitter_ms > 0 ? ` ±${formatMs(s.jitter_ms)}` : '');
		case 'call':
			return `run ${JSON.stringify(library.find((m) => m.id === s.macro_id)?.name ?? `[Deleted macro: ${s.macro_id}]`)}`;
		case 'repeat':
			return s.times === 0 ? 'repeat forever {' : `repeat ${s.times}x {`;
	}
}

export function printScript(steps: Step[], library: Macro[] = [], indent = ''): string {
	const lines: string[] = [];
	for (const s of steps) {
		const note = s.note ? `  // ${s.note}` : '';
		lines.push(`${indent}${s.enabled ? '' : 'skip '}${printHead(s, library)}${note}`);
		if (s.kind === 'repeat') {
			const inner = printScript(s.steps, library, indent + '  ');
			if (inner) lines.push(inner);
			lines.push(`${indent}}`);
		}
	}
	return lines.join('\n');
}
