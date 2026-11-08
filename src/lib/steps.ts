// Pure operations on a macro's step tree. The editor calls these; they never touch
// the DOM or the backend, so they are unit-tested directly.

import type { Kind, Step } from './types';
import { newId } from './id';

/** A sensible starting point for each kind of step the user can add. */
export function newStep(kind: Kind, macroId?: string): Step {
	const id = newId();
	const base = { id, enabled: true };
	switch (kind) {
		case 'click':
			return { ...base, kind, button: 'left', count: 1, interval_ms: 100, hold_ms: 0, at: null, jitter_px: 0, jitter_ms: 0 };
		case 'press':
		case 'release':
			return { ...base, kind, button: 'left', at: null };
		case 'move':
			return { ...base, kind, to: { x: 0, y: 0 }, relative: false, duration_ms: 250, curve: 'human' };
		case 'drag':
			return { ...base, kind, button: 'left', from: null, to: { x: 0, y: 0 }, duration_ms: 400, curve: 'ease', relative: false };
		case 'path':
			return { ...base, kind, samples: [], relative: false };
		case 'scroll':
			return { ...base, kind, dx: 0, dy: 3, at: null };
		case 'key':
			return { ...base, kind, keys: 'Enter', count: 1, interval_ms: 100, hold_ms: 0 };
		case 'key_down':
		case 'key_up':
			return { ...base, kind, keys: 'Shift' };
		case 'type':
			return { ...base, kind, text: '', delay_ms: 30 };
		case 'wait':
			return { ...base, kind, ms: 1000, jitter_ms: 0 };
		case 'call':
			if (!macroId) throw new Error('Pick a macro to run first.');
			return { ...base, kind, macro_id: macroId };
		case 'repeat':
			return { ...base, kind, times: 3, steps: [] };
	}
}

export interface Location {
	list: Step[];
	index: number;
	parent: Step | null;
}

export function locate(steps: Step[], id: string, parent: Step | null = null): Location | null {
	for (let i = 0; i < steps.length; i++) {
		const s = steps[i];
		if (s.id === id) return { list: steps, index: i, parent };
		if (s.kind === 'repeat') {
			const inner = locate(s.steps, id, s);
			if (inner) return inner;
		}
	}
	return null;
}

export function find(steps: Step[], id: string): Step | null {
	const loc = locate(steps, id);
	return loc ? loc.list[loc.index] : null;
}

export function walk(steps: Step[], fn: (s: Step, depth: number) => void, depth = 0) {
	for (const s of steps) {
		fn(s, depth);
		if (s.kind === 'repeat') walk(s.steps, fn, depth + 1);
	}
}

export function count(steps: Step[]): number {
	let n = 0;
	walk(steps, () => n++);
	return n;
}

/** Ids in reading order, the order the run and keyboard navigation follow. */
export function order(steps: Step[]): string[] {
	const out: string[] = [];
	walk(steps, (s) => out.push(s.id));
	return out;
}

function contains(step: Step, id: string): boolean {
	return step.kind === 'repeat' && !!locate(step.steps, id);
}

/** Deep copy with fresh ids. */
export function cloneStep(s: Step): Step {
	// Steps are plain JSON data. JSON (not structuredClone) also copies the live, reactive
	// steps the editor holds, which structuredClone refuses.
	const copy = JSON.parse(JSON.stringify(s)) as Step;
	const reid = (x: Step) => {
		x.id = newId();
		if (x.kind === 'repeat') x.steps.forEach(reid);
	};
	reid(copy);
	return copy;
}

/** Insert after `afterId` (same list), or at the end of `steps` when not found / null. */
export function insertAfter(steps: Step[], afterId: string | null, items: Step[]): void {
	const loc = afterId ? locate(steps, afterId) : null;
	if (loc) loc.list.splice(loc.index + 1, 0, ...items);
	else steps.push(...items);
}

/** Insert inside a repeat, at its start. */
export function insertInto(steps: Step[], repeatId: string, items: Step[]): boolean {
	const target = find(steps, repeatId);
	if (target?.kind !== 'repeat') return false;
	target.steps.unshift(...items);
	return true;
}

export function remove(steps: Step[], ids: Iterable<string>): Step[] {
	const removed: Step[] = [];
	for (const id of ids) {
		const loc = locate(steps, id);
		if (loc) removed.push(...loc.list.splice(loc.index, 1));
	}
	return removed;
}

export function duplicate(steps: Step[], ids: string[]): string[] {
	const fresh: string[] = [];
	// Duplicate each selected root once, right after the last of its siblings in the selection.
	for (const id of rootsOf(steps, ids)) {
		const loc = locate(steps, id);
		if (!loc) continue;
		const copy = cloneStep(loc.list[loc.index]);
		loc.list.splice(loc.index + 1, 0, copy);
		fresh.push(copy.id);
	}
	return fresh;
}

/** Selected ids whose ancestors are not also selected. */
export function rootsOf(steps: Step[], ids: string[]): string[] {
	const set = new Set(ids);
	return order(steps).filter((id) => {
		if (!set.has(id)) return false;
		for (const other of set) {
			if (other !== id) {
				const o = find(steps, other);
				if (o && contains(o, id)) return false;
			}
		}
		return true;
	});
}

/**
 * Wrap the selected steps in a repeat. They must share a parent; the loop takes the
 * place of the first one. Returns the new loop's id.
 */
export function wrapInRepeat(steps: Step[], ids: string[], times = 3): string | null {
	const roots = rootsOf(steps, ids);
	if (!roots.length) return null;
	const first = locate(steps, roots[0]);
	if (!first) return null;
	const sameList = roots.every((id) => locate(steps, id)?.list === first.list);
	if (!sameList) return null;
	const indices = roots.map((id) => first.list.findIndex((s) => s.id === id)).sort((a, b) => a - b);
	const items = indices.map((i) => first.list[i]);
	for (const i of [...indices].reverse()) first.list.splice(i, 1);
	const loop: Step = { id: newId(), enabled: true, kind: 'repeat', times, steps: items };
	first.list.splice(indices[0], 0, loop);
	return loop.id;
}

/** Replace a repeat with its children. */
export function unwrap(steps: Step[], repeatId: string): void {
	const loc = locate(steps, repeatId);
	const s = loc?.list[loc.index];
	if (!loc || s?.kind !== 'repeat') return;
	loc.list.splice(loc.index, 1, ...s.steps);
}

export type Drop = { before: string } | { after: string } | { into: string } | { end: true };

/** Move steps to a drop position. A loop is never moved into itself. */
export function move(steps: Step[], ids: string[], drop: Drop): boolean {
	const roots = rootsOf(steps, ids);
	const targetId = 'before' in drop ? drop.before : 'after' in drop ? drop.after : 'into' in drop ? drop.into : null;
	if (targetId) {
		if (roots.includes(targetId) && !('into' in drop)) return false;
		for (const r of roots) {
			const s = find(steps, r);
			if (s && (r === targetId || contains(s, targetId))) return false;
		}
	}
	const moving = roots.map((id) => find(steps, id)).filter((s): s is Step => !!s);
	remove(steps, roots);
	if ('end' in drop) {
		steps.push(...moving);
		return true;
	}
	if ('into' in drop) {
		const loop = find(steps, drop.into);
		if (loop?.kind !== 'repeat') return false;
		loop.steps.unshift(...moving);
		return true;
	}
	const loc = locate(steps, 'before' in drop ? drop.before : drop.after);
	if (!loc) {
		steps.push(...moving);
		return true;
	}
	loc.list.splice('before' in drop ? loc.index : loc.index + 1, 0, ...moving);
	return true;
}

/** Move one step up or down among its siblings (Alt+Arrow). */
export function nudge(steps: Step[], id: string, delta: -1 | 1): boolean {
	const loc = locate(steps, id);
	if (!loc) return false;
	const j = loc.index + delta;
	if (j < 0 || j >= loc.list.length) return false;
	const [s] = loc.list.splice(loc.index, 1);
	loc.list.splice(j, 0, s);
	return true;
}
