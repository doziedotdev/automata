import type { Macro, Step } from './types';

export const MAX_DEPTH = 8;

/** Disabled steps still hold references, including those inside disabled loops. */
export function directCallees(steps: Step[]): string[] {
	const ids = new Set<string>();
	for (const step of steps) {
		if (step.kind === 'call') ids.add(step.macro_id);
		if (step.kind === 'repeat') for (const id of directCallees(step.steps)) ids.add(id);
	}
	return [...ids];
}

export function callers(macros: Macro[], id: string): Macro[] {
	return macros.filter((m) => m.id !== id && directCallees(m.steps).includes(id)).sort((a, b) => a.name.localeCompare(b.name));
}

export function deleteError(macros: Macro[], id: string): string | null {
	const used = callers(macros, id);
	if (!used.length) return null;
	return `“${macros.find((m) => m.id === id)?.name ?? id}” is run by ${used.map((m) => `“${m.name}”`).join(', ')}. Remove those Run macro steps first.`;
}

/** Validate every root: a new edge can also make an existing caller too deep. */
export function chainError(macros: Macro[]): string | null {
	const byId = new Map(macros.map((m) => [m.id, m]));
	function visit(m: Macro, path: Macro[]): string | null {
		const chain = [...path, m];
		const names = chain.map((x) => `“${x.name}”`).join(' → ');
		if (path.some((x) => x.id === m.id)) return `${names}: a macro cannot run itself, even through another macro. Remove one of these Run macro steps.`;
		if (chain.length > MAX_DEPTH) return `${names}: macros can run other macros at most 8 deep. Remove one of these Run macro steps.`;
		for (const id of directCallees(m.steps)) {
			const next = byId.get(id);
			if (!next) return `“${m.name}” runs a macro that no longer exists. Remove that step or pick another macro.`;
			const error = visit(next, chain);
			if (error) return error;
		}
		return null;
	}
	for (const m of macros) {
		const error = visit(m, []);
		if (error) return error;
	}
	return null;
}

export function validTargets(macros: Macro[], sourceId: string, stepId?: string): Macro[] {
	const source = macros.find((m) => m.id === sourceId);
	if (!source) return [];
	function replace(steps: Step[], target: string): Step[] {
		return steps.map((s) => s.id === stepId && s.kind === 'call' ? { ...s, macro_id: target } : s.kind === 'repeat' ? { ...s, steps: replace(s.steps, target) } : s);
	}
	return macros.filter((target) => {
		if (target.id === sourceId) return false;
		const steps = stepId ? replace(source!.steps, target.id) : [...source!.steps, { id: 'candidate', enabled: true, kind: 'call' as const, macro_id: target.id }];
		return !chainError(macros.map((m) => m.id === sourceId ? { ...m, steps } : m));
	});
}
