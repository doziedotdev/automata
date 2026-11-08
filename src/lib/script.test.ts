import { describe, expect, test } from 'bun:test';
import { parseScript, printScript } from './script';
import type { Step } from './types';
import type { Macro } from './types';

function parse(src: string, prev: Step[] = []): Step[] {
	const r = parseScript(src, prev);
	if (!r.ok) throw new Error(`${r.error.line}:${r.error.col} ${r.error.message}`);
	return r.steps;
}

function error(src: string) {
	const r = parseScript(src);
	if (r.ok) throw new Error(`expected an error for: ${src}`);
	return r.error;
}

/** Drop ids so structures compare by meaning. */
function strip(steps: Step[]): unknown[] {
	return steps.map(({ id: _id, ...rest }) => (rest.kind === 'repeat' ? { ...rest, steps: strip(rest.steps) } : rest));
}

describe('the user’s own sentence', () => {
	test('click 15x wait 15 secs click 15x', () => {
		const steps = parse('click 15x wait 15 secs click 15x');
		expect(steps.map((s) => s.kind)).toEqual(['click', 'wait', 'click']);
		expect(steps[0]).toMatchObject({ kind: 'click', button: 'left', count: 15, interval_ms: 100 });
		expect(steps[1]).toMatchObject({ kind: 'wait', ms: 15_000, jitter_ms: 0 });
		expect(steps[2]).toMatchObject({ kind: 'click', count: 15 });
	});

	test('repeats get a countable default rate; 0ms has to be asked for', () => {
		expect(parse('click 15x')[0]).toMatchObject({ interval_ms: 100 });
		expect(parse('press space 3x')[0]).toMatchObject({ interval_ms: 100 });
		const fast = parse('click 15x every 0ms');
		expect(fast[0]).toMatchObject({ interval_ms: 0 });
		expect(printScript(fast)).toBe('click 15x every 0ms');
	});

	test('with loops', () => {
		const steps = parse('repeat 10 times { click 15x every 50ms; wait 15s }');
		expect(steps).toHaveLength(1);
		const loop = steps[0];
		if (loop.kind !== 'repeat') throw new Error();
		expect(loop.times).toBe(10);
		expect(loop.steps.map((s) => s.kind)).toEqual(['click', 'wait']);
		expect(loop.steps[0]).toMatchObject({ count: 15, interval_ms: 50 });
	});
});

describe('commands', () => {
	test('click options in any order', () => {
		expect(parse('right click every 30ms 4x at 1204, 640 hold 20ms jitter 3px ±5ms')[0]).toMatchObject({
			kind: 'click', button: 'right', count: 4, interval_ms: 30, at: { x: 1204, y: 640 }, hold_ms: 20, jitter_px: 3, jitter_ms: 5
		});
		expect(parse('click x3')[0]).toMatchObject({ count: 3 });
		expect(parse('click twice')[0]).toMatchObject({ count: 2 });
		expect(parse('double click at (5,6)')[0]).toMatchObject({ count: 2, interval_ms: 100, at: { x: 5, y: 6 } });
		expect(parse('double click every 60ms')[0]).toMatchObject({ count: 2, interval_ms: 60 });
		expect(parse('click middle')[0]).toMatchObject({ button: 'middle' });
	});

	test('right click on the next line is its own statement', () => {
		const steps = parse('click 15x\nright click');
		expect(steps.map((s) => (s.kind === 'click' ? s.button : s.kind))).toEqual(['left', 'right']);
		expect(parse('click 2x right click 3x').map((s) => (s.kind === 'click' ? [s.button, s.count] : []))).toEqual([
			['left', 2],
			['right', 3]
		]);
	});

	test('keys', () => {
		expect(parse('press ctrl+shift+s')[0]).toMatchObject({ kind: 'key', keys: 'Ctrl+Shift+S', count: 1 });
		expect(parse('key space 3x every 100ms')[0]).toMatchObject({ kind: 'key', keys: 'Space', count: 3, interval_ms: 100 });
		expect(parse('hold w for 2s')[0]).toMatchObject({ kind: 'key', keys: 'W', hold_ms: 2000 });
		expect(parse('keydown shift; keyup shift').map((s) => s.kind)).toEqual(['key_down', 'key_up']);
		expect(parse('press enter')[0]).toMatchObject({ kind: 'key', keys: 'Enter' });
		expect(parse('release alt')[0]).toMatchObject({ kind: 'key_up', keys: 'Alt' });
	});

	test('mouse presses', () => {
		expect(parse('press')[0]).toMatchObject({ kind: 'press', button: 'left', at: null });
		expect(parse('press right at 10, 20')[0]).toMatchObject({ kind: 'press', button: 'right', at: { x: 10, y: 20 } });
		expect(parse('mouseup')[0]).toMatchObject({ kind: 'release', button: 'left' });
	});

	test('waits, ranges and jitter', () => {
		expect(parse('wait 1.5s')[0]).toMatchObject({ ms: 1500 });
		expect(parse('wait 2 min')[0]).toMatchObject({ ms: 120_000 });
		expect(parse('wait 1-3s')[0]).toMatchObject({ ms: 2000, jitter_ms: 1000 });
		expect(parse('wait 500ms to 2s')[0]).toMatchObject({ ms: 1250, jitter_ms: 750 });
		expect(parse('wait 2s ±300ms')[0]).toMatchObject({ ms: 2000, jitter_ms: 300 });
		expect(parse('sleep 10ms')[0]).toMatchObject({ kind: 'wait', ms: 10 });
	});

	test('movement', () => {
		expect(parse('move to 800, 600 over 300ms human')[0]).toMatchObject({ kind: 'move', to: { x: 800, y: 600 }, duration_ms: 300, curve: 'human', relative: false });
		expect(parse('move 10,10')[0]).toMatchObject({ curve: 'instant', duration_ms: 0 });
		expect(parse('move by 30, -10 in 50ms')[0]).toMatchObject({ relative: true, to: { x: 30, y: -10 } });
		expect(parse('drag from 100, 200 to 400, 200 over 500ms')[0]).toMatchObject({
			kind: 'drag', from: { x: 100, y: 200 }, to: { x: 400, y: 200 }, duration_ms: 500, relative: false
		});
		expect(parse('drag right by 50, 0')[0]).toMatchObject({ button: 'right', relative: true, from: null });
		expect(parse('scroll down 3 at 5, 5')[0]).toMatchObject({ kind: 'scroll', dy: 3, dx: 0, at: { x: 5, y: 5 } });
		expect(parse('scroll up')[0]).toMatchObject({ dy: -1 });
		expect(parse('scroll left 2')[0]).toMatchObject({ dx: -2, dy: 0 });
	});

	test('text with quotes and escapes', () => {
		expect(parse('type "say \\"hi\\"\\n" every 40ms')[0]).toMatchObject({ kind: 'type', text: 'say "hi"\n', delay_ms: 40 });
		expect(parse("type 'it works'")[0]).toMatchObject({ text: 'it works' });
	});

	test('skip, notes and comments', () => {
		const steps = parse('// a comment line\nskip click  // warm up\nwait 1s');
		expect(steps[0]).toMatchObject({ kind: 'click', enabled: false, note: 'warm up' });
		expect(steps[1]).toMatchObject({ kind: 'wait', enabled: true });
	});

	test('loops nest, and forever is zero', () => {
		const steps = parse('repeat forever {\n  repeat 3x {\n    click\n  }\n  wait 1s\n}\nloop { press space }');
		expect(steps[0]).toMatchObject({ kind: 'repeat', times: 0 });
		expect(steps[1]).toMatchObject({ kind: 'repeat', times: 0 });
	});
});

describe('errors say what is wrong and where', () => {
	test('missing unit', () => {
		expect(error('wait 15')).toMatchObject({ line: 1, col: 6, message: 'Add a unit to 15: 15s or 15ms' });
	});
	test('unknown command', () => {
		expect(error('click\nclak 3x').message).toContain('Unknown command "clak"');
		expect(error('click\nclak 3x').line).toBe(2);
	});
	test('bad key', () => {
		expect(error('press ctrl+bogus').message).toBe('Unknown key "bogus"');
	});
	test('unclosed and stray braces', () => {
		expect(error('repeat 3x {\n click').message).toContain('missing its closing }');
		expect(error('click }').message).toContain('no repeat for this }');
		expect(error('repeat 3x click').message).toContain('Add {');
	});
	test('stray words', () => {
		expect(error('click 3x banana').message).toBe('"banana" doesn\'t belong in a click');
	});
	test('unknown recorded reference', () => {
		expect(error('path #nope').message).toContain('no recorded movement #nope');
	});
});

describe('printing', () => {
	const sample: Step[] = [
		{ id: 'a', enabled: true, kind: 'click', button: 'left', count: 15, interval_ms: 50, hold_ms: 0, at: { x: 1204, y: 640 }, jitter_px: 0, jitter_ms: 0 },
		{ id: 'b', enabled: true, kind: 'wait', ms: 15_000, jitter_ms: 0 },
		{
			id: 'c', enabled: true, kind: 'repeat', times: 3, note: 'restock',
			steps: [
				{ id: 'd', enabled: true, kind: 'drag', button: 'left', from: { x: 420, y: 300 }, to: { x: 910, y: 312 }, duration_ms: 400, curve: 'ease', relative: false },
				{ id: 'e', enabled: true, kind: 'key', keys: 'Ctrl+S', count: 1, interval_ms: 0, hold_ms: 0 },
				{ id: 'f', enabled: false, kind: 'type', text: 'gg "wp"', delay_ms: 40 },
				{ id: 'g', enabled: true, kind: 'path', relative: true, samples: [[0, 1, 1, 0, 0], [8, 2, 2, 3, -1], [1200, 9, 9, 4, 4]] }
			]
		},
		{ id: 'h', enabled: true, kind: 'wait', ms: 2000, jitter_ms: 300 },
		{ id: 'i', enabled: true, kind: 'scroll', dx: 0, dy: -4, at: null },
		{ id: 'j', enabled: true, kind: 'move', to: { x: 5, y: 6 }, relative: false, duration_ms: 250, curve: 'human' },
		{ id: 'k', enabled: true, kind: 'press', button: 'right', at: null },
		{ id: 'l', enabled: true, kind: 'release', button: 'right', at: { x: 1, y: 2 } },
		{ id: 'm', enabled: true, kind: 'key_down', keys: 'W' },
		{ id: 'n', enabled: true, kind: 'key_up', keys: 'W' },
		{ id: 'o', enabled: true, kind: 'click', button: 'x2', count: 1, interval_ms: 0, hold_ms: 15, at: null, jitter_px: 2, jitter_ms: 10 },
		{
			id: 'p', enabled: true, kind: 'drag', button: 'left', from: { x: 0, y: 0 }, to: { x: 50, y: 0 }, duration_ms: 40, curve: 'ease', relative: false,
			path: [[0, 0, 0, 0, 0], [24, 50, 0, 0, 0]]
		}
	];

	test('reads like the description of the macro', () => {
		expect(printScript(sample.slice(0, 4))).toBe(
			[
				'click 15x every 50ms at 1204, 640',
				'wait 15s',
				'repeat 3x {  // restock',
				'  drag from 420, 300 to 910, 312 over 400ms',
				'  press Ctrl+S',
				'  skip type "gg \\"wp\\"" every 40ms',
				'  path #g (3 points, 1.2s)',
				'}',
				'wait 2s ±300ms'
			].join('\n')
		);
	});

	test('every step round-trips, keeping ids and recorded movement', () => {
		const text = printScript(sample);
		const back = parse(text, sample);
		expect(strip(back)).toEqual(strip(sample));
		expect(back.map((s) => s.id)).toEqual(sample.map((s) => s.id));
		expect(printScript(back)).toBe(text);
	});

	test('editing one line keeps the other ids', () => {
		const text = printScript(sample).replace('wait 15s', 'wait 20s');
		const back = parse(text, sample);
		expect(back[0].id).toBe('a');
		expect(back[1].id).not.toBe('b');
		expect(back[2].id).toBe('c');
	});
});

describe('macro calls', () => {
	const library: Macro[] = [{ id: 'saved', name: 'Restock', steps: [], repeat: 3, speed: 2, created: 0, updated: 0 }];
	test('run and run macro resolve names without case and round-trip with stable ids', () => {
		for (const text of ['run "restock"', 'run macro "RESTOCK"']) {
			const result = parseScript(text, [], library);
			expect(result.ok).toBe(true);
			if (!result.ok) return;
			expect(result.steps[0]).toMatchObject({ kind: 'call', macro_id: 'saved' });
			const printed = printScript(result.steps, library);
			expect(printed).toBe('run "Restock"');
			expect(parseScript(printed, result.steps, library)).toEqual(result);
		}
	});
	test('unknown names and missing ids fail clearly', () => {
		const unknown = parseScript('run "Gone"', [], library);
		expect(unknown.ok).toBe(false);
		if (!unknown.ok) expect(unknown.error.message).toContain('Unknown macro “Gone”');
		const printed = printScript([{ id: 'call', enabled: true, kind: 'call', macro_id: 'missing' }], library);
		expect(printed).toContain('[Deleted macro: missing]');
		expect(parseScript(printed, [], library).ok).toBe(false);
	});
});
