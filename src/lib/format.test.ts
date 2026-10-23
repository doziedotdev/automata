import { describe, expect, test } from 'bun:test';
import { formatMs, visibleWhitespace } from './format';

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

describe('durations', () => {
	test('shortest exact spelling', () => {
		expect([formatMs(50), formatMs(1500), formatMs(15_000), formatMs(120_000), formatMs(90_000)]).toEqual(['50ms', '1.5s', '15s', '2m', '90s']);
	});
});
