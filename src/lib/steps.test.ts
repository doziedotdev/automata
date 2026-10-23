import { describe, expect, test } from 'bun:test';
import { duplicate, find, move, newStep, nudge, order, remove, rootsOf, unwrap, wrapInRepeat } from './steps';
import type { Step } from './types';

function wait(id: string, ms = 100): Step {
	return { id, enabled: true, kind: 'wait', ms, jitter_ms: 0 };
}
function loop(id: string, steps: Step[], times = 2): Step {
	return { id, enabled: true, kind: 'repeat', times, steps };
}
function tree(): Step[] {
	return [wait('a'), loop('L', [wait('b'), wait('c')]), wait('d')];
}

describe('step tree', () => {
	test('reading order walks into loops', () => {
		expect(order(tree())).toEqual(['a', 'L', 'b', 'c', 'd']);
	});

	test('new steps have the right shape', () => {
		for (const kind of ['click', 'wait', 'key', 'type', 'repeat', 'drag', 'move', 'scroll'] as const) {
			const s = newStep(kind);
			expect(s.kind).toBe(kind);
			expect(s.id).toHaveLength(10);
		}
	});

	test('wrap siblings in a loop and unwrap again', () => {
		const t = tree();
		const id = wrapInRepeat(t, ['d', 'a'], 5)!;
		// a and d are siblings at the root; the loop takes a's place.
		expect(order(t)).toEqual([id, 'a', 'd', 'L', 'b', 'c']);
		expect(find(t, id)).toMatchObject({ kind: 'repeat', times: 5 });
		unwrap(t, id);
		expect(order(t)).toEqual(['a', 'd', 'L', 'b', 'c']);
	});

	test('cannot wrap steps from different levels', () => {
		expect(wrapInRepeat(tree(), ['a', 'b'])).toBeNull();
	});

	test('selection roots ignore children of selected loops', () => {
		expect(rootsOf(tree(), ['b', 'L', 'd'])).toEqual(['L', 'd']);
	});

	test('duplicate copies loops deeply with fresh ids', () => {
		const t = tree();
		const [copy] = duplicate(t, ['L']);
		expect(order(t)).toHaveLength(8);
		const c = find(t, copy)!;
		if (c.kind !== 'repeat') throw new Error();
		expect(c.steps.map((s) => s.id)).not.toContain('b');
	});

	test('duplicate works on proxied (reactive) steps, as the editor holds them', () => {
		const t = tree().map((s) => new Proxy(s, {}));
		expect(duplicate(t, ['a'])).toHaveLength(1);
		expect(order(t)).toHaveLength(6);
	});

	test('move between levels and refuse moving a loop into itself', () => {
		const t = tree();
		expect(move(t, ['a'], { into: 'L' })).toBe(true);
		expect(order(t)).toEqual(['L', 'a', 'b', 'c', 'd']);
		expect(move(t, ['d'], { before: 'b' })).toBe(true);
		expect(order(t)).toEqual(['L', 'a', 'd', 'b', 'c']);
		expect(move(t, ['L'], { after: 'b' })).toBe(false);
		expect(move(t, ['L'], { into: 'L' })).toBe(false);
		expect(move(t, ['b'], { end: true })).toBe(true);
		expect(order(t)).toEqual(['L', 'a', 'd', 'c', 'b']);
	});

	test('nudge stays within siblings', () => {
		const t = tree();
		expect(nudge(t, 'c', -1)).toBe(true);
		expect(order(t)).toEqual(['a', 'L', 'c', 'b', 'd']);
		expect(nudge(t, 'c', -1)).toBe(false);
	});

	test('remove returns what it removed', () => {
		const t = tree();
		expect(remove(t, ['c', 'a']).map((s) => s.id)).toEqual(['c', 'a']);
		expect(order(t)).toEqual(['L', 'b', 'd']);
	});
});
