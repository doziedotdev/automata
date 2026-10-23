import { describe, expect, test } from 'bun:test';
import { formatMs, textSegments, visibleWhitespace } from './format';

describe('visible whitespace', () => {
	test('text that is only spaces shows every space', () => {
		expect(visibleWhitespace('   ')).toBe('␣␣␣');
	});
	test('single spaces between words stay readable', () => {
		expect(visibleWhitespace('hello there')).toBe('hello there');
	});
	test('leading, trailing and doubled spaces are marked', () => {
		expect(visibleWhitespace(' hi  there ')).toBe('␣hi␣␣there␣');
	});
	test('newlines and tabs are marked', () => {
		expect(visibleWhitespace('a\nb\tc')).toBe('a⏎b⇥c');
	});
});

describe('text segments for keycap display', () => {
	test('only spaces is one Space key with a count', () => {
		expect(textSegments('   ')).toEqual([{ key: 'Space', count: 3 }]);
	});
	test('words with single spaces stay plain text', () => {
		expect(textSegments('hello there')).toEqual([{ text: 'hello there' }]);
	});
	test('newline, tab, doubled and edge spaces become keys', () => {
		expect(textSegments(' hi  there\n')).toEqual([
			{ key: 'Space', count: 1 },
			{ text: 'hi' },
			{ key: 'Space', count: 2 },
			{ text: 'there' },
			{ key: 'Enter', count: 1 }
		]);
		expect(textSegments('a\tb')).toEqual([{ text: 'a' }, { key: 'Tab', count: 1 }, { text: 'b' }]);
	});
});

describe('durations', () => {
	test('shortest exact spelling', () => {
		expect([formatMs(50), formatMs(1500), formatMs(15_000), formatMs(120_000), formatMs(90_000)]).toEqual(['50ms', '1.5s', '15s', '2m', '90s']);
	});
});
