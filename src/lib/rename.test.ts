import { describe, expect, test } from 'bun:test';
import { checkName } from './rename';

const macros = [
	{ id: 'a', name: 'Farm loop' },
	{ id: 'b', name: 'Fill timesheet' }
];

describe('checkName', () => {
	test('trims surrounding whitespace', () => {
		expect(checkName('  Daily run \t', macros, 'a')).toEqual({ ok: true, name: 'Daily run' });
	});

	test('rejects an empty or blank name', () => {
		for (const raw of ['', '   ', '\t\n']) expect(checkName(raw, macros, 'a').ok).toBe(false);
	});

	test('rejects another macro’s name, ignoring case and padding, and names it', () => {
		const r = checkName('  FILL TIMESHEET ', macros, 'a');
		expect(r).toEqual({ ok: false, error: 'Another macro is already called “Fill timesheet”.' });
	});

	test('a macro may be renamed to its own name in another case', () => {
		expect(checkName('farm LOOP', macros, 'a')).toEqual({ ok: true, name: 'farm LOOP' });
	});
});
