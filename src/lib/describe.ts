// Plain-language descriptions of steps, for places that show a step as text: the HUD,
// the recording review, accessible labels and tooltips. The chain editor renders its
// own richer, editable version of the same sentences.

import type { Kind, Macro, Step } from './types';
import { formatDuration, plural, textSegments, visibleWhitespace } from './format';

/** The three punch positions: mouse, keyboard, time. Kinds read by their pattern. */
export type Holes = [boolean, boolean, boolean];

export type Category = 'mouse' | 'motion' | 'keys' | 'time' | 'loop';

export const CATEGORY: Record<Kind, Category> = {
	click: 'mouse', press: 'mouse', release: 'mouse', scroll: 'mouse',
	move: 'motion', drag: 'motion', path: 'motion',
	key: 'keys', key_down: 'keys', key_up: 'keys', type: 'keys',
	wait: 'time',
	repeat: 'loop', call: 'loop'
};

export const HOLES: Record<Category, Holes> = {
	mouse: [true, false, false],
	motion: [true, false, true],
	keys: [false, true, false],
	time: [false, false, true],
	loop: [true, true, true]
};

export const KIND_LABEL: Record<Kind, string> = {
	click: 'Click', press: 'Hold mouse button', release: 'Release mouse button', scroll: 'Scroll',
	move: 'Move', drag: 'Drag', path: 'Recorded movement',
	key: 'Press keys', key_down: 'Hold keys', key_up: 'Release keys', type: 'Type text',
	wait: 'Wait', repeat: 'Repeat', call: 'Run macro'
};

const at = (p: { x: number; y: number } | null) => (p ? `at ${p.x}, ${p.y}` : 'where the mouse is');

export function describe(s: Step, lookup?: (id: string) => Macro | undefined): string {
	switch (s.kind) {
		case 'click': {
			const button = s.button === 'left' ? '' : `${s.button} `;
			const times = s.count === 1 ? '' : ` ${s.count}× every ${formatDuration(s.interval_ms)}`;
			const wander = s.jitter_px ? `, wandering up to ${s.jitter_px} px` : '';
			return `Click ${button}${times} ${at(s.at)}${wander}`.replace(/\s+/g, ' ').trim();
		}
		case 'press':
			return `Hold down the ${s.button} button ${at(s.at)}`;
		case 'release':
			return `Let go of the ${s.button} button`;
		case 'scroll': {
			const dir = s.dy > 0 ? 'down' : s.dy < 0 ? 'up' : s.dx > 0 ? 'right' : 'left';
			return `Scroll ${dir} ${plural(Math.abs(s.dy || s.dx), 'notch', 'notches')} ${at(s.at)}`;
		}
		case 'move':
			return s.relative ? `Move by ${s.to.x}, ${s.to.y}` : `Move to ${s.to.x}, ${s.to.y}`;
		case 'drag':
			if (s.path?.length) return `Drag along a recorded path (${formatDuration(s.duration_ms)})`;
			return s.relative ? `Drag by ${s.to.x}, ${s.to.y}` : `Drag ${s.from ? `from ${s.from.x}, ${s.from.y} ` : ''}to ${s.to.x}, ${s.to.y}`;
		case 'path': {
			const span = s.samples.length ? s.samples[s.samples.length - 1][0] - s.samples[0][0] : 0;
			return `Move along a recorded path (${formatDuration(span)})`;
		}
		case 'key':
			return `Press ${s.keys}${s.count === 1 ? '' : ` ${s.count}×`}${s.hold_ms ? `, held ${formatDuration(s.hold_ms)}` : ''}`;
		case 'key_down':
			return `Hold down ${s.keys}`;
		case 'key_up':
			return `Let go of ${s.keys}`;
		case 'type': {
			const segs = textSegments(s.text);
			if (segs.length === 1 && 'key' in segs[0]) return `Press ${segs[0].key}${segs[0].count > 1 ? ` ${segs[0].count}×` : ''}`;
			const text = visibleWhitespace(s.text);
			return `Type “${text.length > 40 ? `${text.slice(0, 40)}…` : text}”`;
		}
		case 'wait':
			return `Wait ${formatDuration(s.ms)}${s.jitter_ms ? `, give or take ${formatDuration(s.jitter_ms)}` : ''}`;
		case 'call':
			return lookup?.(s.macro_id) ? `Run macro “${lookup(s.macro_id)!.name}”` : 'Run deleted macro';
		case 'repeat':
			return s.times === 0 ? 'Repeat forever' : `Repeat ${plural(s.times, 'time')}`;
	}
}

/** Rough duration of one pass through the steps, for "about 32 s per run". `null` when unbounded. */
export function estimateMs(steps: Step[], lookup?: (id: string) => Macro | undefined, speed = 1, seen: string[] = []): number | null {
	let total = 0;
	for (const s of steps) {
		if (!s.enabled) continue;
		switch (s.kind) {
			case 'call': {
				const callee = lookup?.(s.macro_id);
				if (!callee || !callee.repeat || seen.includes(callee.id) || seen.length >= 8) return null;
				const inner = estimateMs(callee.steps, lookup, callee.speed || 1, [...seen, callee.id]);
				if (inner === null) return null;
				total += inner * callee.repeat * speed;
				break;
			}
			case 'click':
				total += Math.max(0, s.count - 1) * s.interval_ms + s.count * s.hold_ms;
				break;
			case 'key':
				total += Math.max(0, s.count - 1) * s.interval_ms + s.count * s.hold_ms;
				break;
			case 'type':
				total += Math.max(0, s.text.length - 1) * s.delay_ms;
				break;
			case 'wait':
				total += s.ms;
				break;
			case 'move':
				total += s.duration_ms;
				break;
			case 'drag':
				total += s.path?.length ? s.duration_ms : s.duration_ms + 80;
				break;
			case 'path':
				total += s.samples.length ? s.samples[s.samples.length - 1][0] - s.samples[0][0] : 0;
				break;
			case 'repeat': {
				if (s.times === 0) return null;
				const inner = estimateMs(s.steps, lookup, speed, seen);
				if (inner === null) return null;
				total += inner * s.times * speed;
				break;
			}
		}
	}
	return total / speed;
}
