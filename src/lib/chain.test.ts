import { expect, test } from 'bun:test';
import { callers, chainError, directCallees, validTargets } from './chain';
import { estimateMs } from './describe';
import type { Macro, Step } from './types';

const call = (id: string, enabled = true): Step => ({ id: `call-${id}`, enabled, kind: 'call', macro_id: id });
const macro = (id: string, steps: Step[] = []): Macro => ({ id, name: id, steps, repeat: 1, speed: 1, created: 0, updated: 0 });

test('disabled and nested steps still reference callees', () => {
	const steps: Step[] = [{ id: 'loop', enabled: false, kind: 'repeat', times: 2, steps: [call('B', false)] }, call('B'), call('C')];
	expect(directCallees(steps)).toEqual(['B', 'C']);
	expect(callers([macro('Z', steps), macro('A', [call('B')]), macro('B')], 'B').map((m) => m.id)).toEqual(['A', 'Z']);
});

test('self calls, indirect cycles and missing targets are refused', () => {
	expect(chainError([macro('A', [call('A')])])).toContain('cannot run itself');
	const library = [macro('A', [call('B')]), macro('B'), macro('C')];
	expect(validTargets(library, 'B').map((m) => m.id)).toEqual(['C']);
	expect(chainError([macro('A', [call('missing', false)])])).toContain('no longer exists');
});

test('eight macros are allowed, nine are refused including through existing callers', () => {
	const library = Array.from({ length: 9 }, (_, i) => macro(String(i), i < 7 ? [call(String(i + 1))] : []));
	expect(chainError(library)).toBeNull();
	expect(validTargets(library, '7').map((m) => m.id)).not.toContain('8');
	library[7].steps = [call('8')];
	expect(chainError(library)).toContain('at most 8 deep');
});

test('replacing a call checks the replacement rather than the stale edge', () => {
	const library = [macro('A', [call('missing')]), macro('B')];
	expect(validTargets(library, 'A', 'call-missing').map((m) => m.id)).toEqual(['B']);
});

test('estimates use each callee speed and repeat, independent of caller speed', () => {
	const wait: Step = { id: 'wait', enabled: true, kind: 'wait', ms: 1000, jitter_ms: 0 };
	const b = { ...macro('B', [wait]), repeat: 3, speed: 2 };
	const lookup = (id: string) => id === 'B' ? b : undefined;
	expect(estimateMs([wait, call('B')], lookup, 4)).toBe(1750);
	expect(estimateMs([{ id: 'loop', enabled: true, kind: 'repeat', times: 2, steps: [call('B')] }], lookup, 4)).toBe(3000);
	expect(estimateMs([call('B')])).toBeNull();
	b.repeat = 0;
	expect(estimateMs([call('B')], lookup)).toBeNull();
});
