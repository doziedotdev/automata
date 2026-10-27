// The real app state against the in-memory backend (the same one the browser preview
// uses): a rename goes through the same save path and comes back after a reload.

import { beforeEach, describe, expect, test } from 'bun:test';
import { app } from './app.svelte';

async function reload() {
	await app.flush();
	await app.init();
}

beforeEach(async () => {
	await app.init();
});

const named = (name: string) => app.macros.find((m) => m.name === name)!;

describe('renaming a macro', () => {
	test('persists and survives a reload, with its id, hotkey and steps untouched', async () => {
		const before = JSON.parse(JSON.stringify(named('Farm loop')));
		app.select(before.id);
		expect(app.renameMacro(before.id, '  Night farm  ')).toEqual({ ok: true, name: 'Night farm' });
		await reload();

		const after = app.macros.find((m) => m.id === before.id)!;
		expect(after.name).toBe('Night farm');
		expect(after.hotkey).toBe('F8');
		expect(after.steps).toEqual(before.steps);
		expect(app.macros.filter((m) => m.name === 'Farm loop')).toHaveLength(0);
		expect(app.macros).toHaveLength(4);
		app.renameMacro(before.id, 'Farm loop');
		await app.flush();
	});

	test('refused names change nothing, in memory or after a reload', async () => {
		const id = named('Inventory sort').id;
		const names = app.macros.map((m) => m.name);
		const empty = app.renameMacro(id, '   ');
		const clash = app.renameMacro(id, 'farm LOOP');
		expect(empty.ok).toBe(false);
		expect(clash.ok).toBe(false);
		await reload();
		expect(app.macros.map((m) => m.name)).toEqual(names);
	});

	test('renaming a macro that is not open opens it, and the selection follows the macro', async () => {
		const id = named('AFK jump').id;
		app.select(named('Farm loop').id);
		app.renameMacro(id, 'Keep alive');
		expect(app.selectedId).toBe(id);
		expect(app.current?.name).toBe('Keep alive');
		expect(app.current?.hotkey).toBe('F10');
		await reload();
		expect(app.macros.find((m) => m.id === id)?.name).toBe('Keep alive');
		app.renameMacro(id, 'AFK jump');
		await app.flush();
	});

	test('undo puts the old name back and saves it', async () => {
		const id = named('Fill timesheet').id;
		app.renameMacro(id, 'Timesheet');
		app.undo();
		await reload();
		expect(app.macros.find((m) => m.id === id)?.name).toBe('Fill timesheet');
	});

	test('a new macro never starts with a name another macro already has, in any case', () => {
		app.createMacro('farm LOOP');
		const created = app.current!;
		expect(created.name).toBe('farm LOOP 2');
		app.deleteMacro(created.id);
	});
});
