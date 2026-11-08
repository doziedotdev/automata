<script lang="ts">
	import { tick } from 'svelte';
	import { Repeat, Copy, EyeOff, Trash2, X } from '@lucide/svelte';
	import { app } from '$lib/app.svelte';
	import * as tree from '$lib/steps';
	import { parseScript, printScript } from '$lib/script';
	import { chainError, validTargets } from '$lib/chain';
	import { plural } from '$lib/format';
	import type { Kind, Step } from '$lib/types';
	import type { ChainContext, InsertAt } from './chain';
	import StepList from './StepList.svelte';
	import AddMenu from './AddMenu.svelte';
	import EmptyChain from './EmptyChain.svelte';

	const m = $derived(app.current!);
	const numbers = $derived(new Map(tree.order(m.steps).map((id, i) => [id, i + 1])));

	let scroller = $state<HTMLDivElement | null>(null);
	let content = $state<HTMLDivElement | null>(null);
	let adding = $state<{ anchor: DOMRect; at: InsertAt } | null>(null);
	/** The anchor of shift-click range selection. */
	let anchorId: string | null = null;

	// --- selection ------------------------------------------------------------------------

	function selectOnly(id: string) {
		app.selection = [id];
		anchorId = id;
	}

	function pointerDown(e: PointerEvent, step: Step) {
		if (e.button !== 0) return;
		const target = e.target as HTMLElement;
		const editing = !!target.closest('input, select, textarea, .tools, .inline-action, [data-grip]');
		if (editing) {
			if (!app.selection.includes(step.id) || app.selection.length > 1) {
				if (!target.closest('.tools')) selectOnly(step.id);
			}
			return;
		}
		e.stopPropagation();
		if (e.shiftKey && anchorId) {
			const ids = tree.order(m.steps);
			const [a, b] = [ids.indexOf(anchorId), ids.indexOf(step.id)].sort((x, y) => x - y);
			app.selection = ids.slice(a, b + 1);
		} else if (e.ctrlKey || e.metaKey) {
			app.selection = app.selection.includes(step.id) ? app.selection.filter((x) => x !== step.id) : [...app.selection, step.id];
			anchorId = step.id;
		} else {
			selectOnly(step.id);
		}
		scroller?.focus({ preventScroll: true });
	}

	// --- adding -----------------------------------------------------------------------------

	function openAdd(anchor: HTMLElement, at: InsertAt) {
		adding = { anchor: anchor.getBoundingClientRect(), at };
	}

	function openAddFromKeyboard() {
		const last = app.selection.at(-1);
		const el = last ? scroller?.querySelector<HTMLElement>(`[data-step="${last}"]`) : scroller?.querySelector<HTMLElement>('[data-drop-end="root"]');
		if (el) openAdd(el, last ? { after: last } : { end: true });
	}

	async function add(kind: Kind) {
		const at = adding?.at ?? { end: true };
		adding = null;
		// Default to a macro that ends, so the steps after this one run.
		const targets = kind === 'call' ? validTargets(app.macros, m.id) : [];
		const target = targets.find((t) => t.repeat !== 0) ?? targets[0];
		if (kind === 'call' && !target) return;
		const step = tree.newStep(kind, target?.id);
		app.editSteps((steps) => insert(steps, at, [step]));
		selectOnly(step.id);
		await tick();
		const el = scroller?.querySelector<HTMLElement>(`[data-step="${step.id}"]`);
		el?.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
		// Start editing straight away: the first value in the new sentence.
		el?.querySelector<HTMLElement>('.body input, .body select, .body button')?.focus();
	}

	function insert(steps: Step[], at: InsertAt, items: Step[]) {
		if ('after' in at) tree.insertAfter(steps, at.after, items);
		else if ('inside' in at) {
			const loop = tree.find(steps, at.inside);
			if (loop?.kind === 'repeat') loop.steps.push(...items);
			else steps.push(...items);
		} else steps.push(...items);
	}

	function remove(ids: string[]) {
		const roots = tree.rootsOf(m.steps, ids);
		if (!roots.length) return;
		const order = tree.order(m.steps);
		const next = order.slice(order.indexOf(roots.at(-1)!) + 1).find((id) => !roots.includes(id) && !roots.some((r) => tree.find([tree.find(m.steps, r)!], id)));
		app.editSteps((s) => tree.remove(s, roots));
		app.selection = next && tree.find(m.steps, next) ? [next] : [];
		app.toast(`Deleted ${plural(roots.length, 'step')}`, 'info', { label: 'Undo', run: () => app.undo() });
	}

	// --- drag to reorder, by the punched edge -------------------------------------------------

	type Drop = tree.Drop;
	let drag = $state<{ ids: string[]; startY: number; startX: number; active: boolean; drop: Drop | null; line: { top: number; left: number; width: number } | null } | null>(null);

	function gripDown(e: PointerEvent, step: Step) {
		if (e.button !== 0) return;
		e.preventDefault();
		e.stopPropagation();
		const ids = app.selection.includes(step.id) ? [...app.selection] : [step.id];
		if (!app.selection.includes(step.id)) selectOnly(step.id);
		drag = { ids, startX: e.clientX, startY: e.clientY, active: false, drop: null, line: null };
		window.addEventListener('pointermove', dragMove);
		window.addEventListener('pointerup', dragEnd, { once: true });
		scroller?.focus({ preventScroll: true });
	}

	function dragMove(e: PointerEvent) {
		if (!drag || !content) return;
		if (!drag.active && Math.hypot(e.clientX - drag.startX, e.clientY - drag.startY) < 4) return;
		drag.active = true;
		const box = content.getBoundingClientRect();
		const hit = document.elementFromPoint(e.clientX, e.clientY) as HTMLElement | null;
		const end = hit?.closest<HTMLElement>('[data-drop-end]');
		const card = hit?.closest<HTMLElement>('[data-step]');
		drag.drop = null;
		drag.line = null;
		if (end) {
			const owner = end.dataset.dropEnd!;
			const r = end.getBoundingClientRect();
			if (owner === 'root') drag.drop = { end: true };
			else {
				const loop = tree.find(m.steps, owner);
				drag.drop = loop?.kind === 'repeat' && loop.steps.length ? { after: loop.steps[loop.steps.length - 1].id } : { into: owner };
			}
			drag.line = { top: r.top - box.top - 4, left: r.left - box.left, width: Math.max(160, r.width) };
		} else if (card) {
			const id = card.dataset.step!;
			if (drag.ids.includes(id)) return;
			const step = tree.find(m.steps, id);
			const r = card.getBoundingClientRect();
			const lower = e.clientY > r.top + r.height / 2;
			if (step?.kind === 'repeat' && lower) {
				drag.drop = { into: id };
				drag.line = { top: r.bottom - box.top + 4, left: r.left - box.left + 56, width: r.width - 56 };
			} else {
				drag.drop = lower ? { after: id } : { before: id };
				drag.line = { top: (lower ? r.bottom + 3 : r.top - 3) - box.top - 1, left: r.left - box.left, width: r.width };
			}
		}
		// Scroll when dragging near the edges.
		const s = scroller!.getBoundingClientRect();
		if (e.clientY < s.top + 40) scroller!.scrollTop -= 12;
		else if (e.clientY > s.bottom - 40) scroller!.scrollTop += 12;
	}

	function dragEnd() {
		window.removeEventListener('pointermove', dragMove);
		const d = drag;
		drag = null;
		if (d?.active && d.drop) {
			const drop = d.drop;
			let moved = false;
			app.editSteps((s) => (moved = tree.move(s, d.ids, drop)));
			if (!moved) app.toast('A loop can’t be moved inside itself.', 'info');
		}
	}

	// --- the shuttle -------------------------------------------------------------------------

	const runningHere = $derived(app.progress?.macroId === m.id ? app.progress : null);
	let shuttle = $state<{ top: number; height: number; left: number } | null>(null);
	let userScrolledAt = 0;

	// Re-measure the shuttle whenever the chain's layout changes (window resize, header wrap).
	let layout = $state(0);
	$effect(() => {
		if (!content || !scroller) return;
		const ro = new ResizeObserver(() => layout++);
		ro.observe(content);
		ro.observe(scroller);
		return () => ro.disconnect();
	});

	$effect(() => {
		const id = runningHere?.calls[0]?.id ?? runningHere?.stepId;
		void numbers;
		void layout;
		if (!id || !content) {
			shuttle = null;
			return;
		}
		const el = content.querySelector<HTMLElement>(`[data-step="${id}"]`);
		if (!el) return;
		// The shuttle rides the punched edge of the active card, into loops and out again.
		const r = el.getBoundingClientRect();
		const c = content.getBoundingClientRect();
		shuttle = { top: r.top - c.top + 6, height: r.height - 12, left: r.left - c.left + 3 };
		// Follow the run (whole card in view) unless the user scrolled away in the last few seconds.
		if (Date.now() - userScrolledAt > 3000) {
			const reduced = matchMedia('(prefers-reduced-motion: reduce)').matches;
			const s = scroller!.getBoundingClientRect();
			const partlyHidden = r.top < s.top || r.bottom > s.bottom;
			el.scrollIntoView({ block: 'nearest', behavior: reduced || partlyHidden ? 'auto' : 'smooth' });
		}
	});

	// --- keyboard ------------------------------------------------------------------------------

	async function copySelection(cut = false) {
		const roots = tree.rootsOf(m.steps, app.selection);
		if (!roots.length) return;
		const steps = roots.map((id) => tree.find(m.steps, id)!).map((s) => $state.snapshot(s) as Step);
		await navigator.clipboard.writeText(printScript(steps, app.macros));
		if (cut) remove(roots);
		else app.toast(`Copied ${plural(roots.length, 'step')} as text. Paste into any macro, or share it.`, 'success');
	}

	async function paste() {
		let text = '';
		try {
			text = await navigator.clipboard.readText();
		} catch {
			return;
		}
		const r = parseScript(text, m.steps, app.macros);
		if (!r.ok) {
			app.toast(`The clipboard isn’t a list of steps (line ${r.error.line}: ${r.error.message}).`, 'error');
			return;
		}
		// Fresh ids, so pasting twice gives two copies.
		const items = r.steps.map(tree.cloneStep);
		const error = chainError(app.macros.map((x) => x.id === m.id ? { ...x, steps: [...x.steps, ...items] } : x));
		if (error) return app.toast(error, 'error');
		const after = app.selection.at(-1) ?? null;
		app.editSteps((s) => tree.insertAfter(s, after, items));
		app.selection = items.map((s) => s.id);
	}

	function keydown(e: KeyboardEvent) {
		if (adding || drag) return;
		// Keys typed into a step's fields belong to the field, not to the chain.
		const field = (e.target as HTMLElement).closest('input, select, textarea, .keys');
		if (field) {
			if (e.key === 'Escape') {
				(document.activeElement as HTMLElement | null)?.blur();
				scroller?.focus({ preventScroll: true });
			}
			return;
		}
		const ids = tree.order(m.steps);
		const cur = app.selection.at(-1);
		const i = cur ? ids.indexOf(cur) : -1;
		const ctrl = e.ctrlKey || e.metaKey;
		const go = (j: number) => {
			const id = ids[Math.max(0, Math.min(ids.length - 1, j))];
			if (!id) return;
			if (e.shiftKey && anchorId) {
				const [a, b] = [ids.indexOf(anchorId), ids.indexOf(id)].sort((x, y) => x - y);
				app.selection = ids.slice(a, b + 1);
			} else selectOnly(id);
			scroller?.querySelector(`[data-step="${id}"]`)?.scrollIntoView({ block: 'nearest' });
		};

		if (e.key === 'ArrowDown' && e.altKey && cur) {
			e.preventDefault();
			app.editSteps((s) => tree.nudge(s, cur, 1));
		} else if (e.key === 'ArrowUp' && e.altKey && cur) {
			e.preventDefault();
			app.editSteps((s) => tree.nudge(s, cur, -1));
		} else if (e.key === 'ArrowDown') {
			e.preventDefault();
			go(i + 1);
		} else if (e.key === 'ArrowUp') {
			e.preventDefault();
			go(i < 0 ? ids.length - 1 : i - 1);
		} else if (e.key === 'Home') {
			e.preventDefault();
			go(0);
		} else if (e.key === 'End') {
			e.preventDefault();
			go(ids.length - 1);
		} else if (e.key === 'Enter' && cur) {
			e.preventDefault();
			scroller?.querySelector<HTMLElement>(`[data-step="${cur}"] .body input, [data-step="${cur}"] .body select, [data-step="${cur}"] .body button`)?.focus();
		} else if ((e.key === 'Delete' || e.key === 'Backspace') && app.selection.length) {
			e.preventDefault();
			remove(app.selection);
		} else if (ctrl && e.key.toLowerCase() === 'd' && app.selection.length) {
			e.preventDefault();
			let fresh: string[] = [];
			app.editSteps((s) => (fresh = tree.duplicate(s, app.selection)));
			app.selection = fresh;
		} else if (ctrl && e.key.toLowerCase() === 'g' && !e.shiftKey && app.selection.length) {
			e.preventDefault();
			let loop: string | null = null;
			app.editSteps((s) => (loop = tree.wrapInRepeat(s, app.selection)));
			if (loop) selectOnly(loop);
			else app.toast('Steps in different loops can’t be looped together. Select steps side by side.', 'info');
		} else if (ctrl && e.key.toLowerCase() === 'g' && e.shiftKey && cur) {
			e.preventDefault();
			const s = tree.find(m.steps, cur);
			if (s?.kind === 'repeat') app.editSteps((steps) => tree.unwrap(steps, cur));
		} else if (ctrl && e.key === '/' && app.selection.length) {
			e.preventDefault();
			const steps = app.selection.map((id) => tree.find(m.steps, id)).filter((s): s is Step => !!s);
			const enable = steps.some((s) => !s.enabled);
			app.edit(() => steps.forEach((s) => (s.enabled = enable)));
		} else if (ctrl && e.key.toLowerCase() === 'a') {
			e.preventDefault();
			app.selection = ids;
		} else if (ctrl && e.key.toLowerCase() === 'c') {
			e.preventDefault();
			void copySelection();
		} else if (ctrl && e.key.toLowerCase() === 'x') {
			e.preventDefault();
			void copySelection(true);
		} else if (ctrl && e.key.toLowerCase() === 'v') {
			e.preventDefault();
			void paste();
		} else if ((e.key === 'a' || e.key === 'Insert') && !ctrl && !e.altKey) {
			e.preventDefault();
			openAddFromKeyboard();
		} else if (e.key === 'Escape') {
			app.selection = [];
		}
	}

	const ctx: ChainContext = {
		number: (id) => numbers.get(id) ?? 0,
		pointerDown,
		gripDown,
		openAdd,
		remove,
		dragging: (id) => !!drag?.active && drag.ids.includes(id)
	};
</script>

<div
	class="scroller"
	bind:this={scroller}
	tabindex="0"
	role="listbox"
	aria-multiselectable="true"
	aria-label="Steps of {m.name}"
	aria-activedescendant={app.selection.length ? `step-${app.selection.at(-1)}` : undefined}
	onkeydown={keydown}
	onfocus={(e) => {
		// Arriving by keyboard with nothing selected: start on the first step.
		if (e.target === e.currentTarget && !app.selection.length && m.steps[0] && e.currentTarget.matches(':focus-visible')) selectOnly(m.steps[0].id);
	}}
	onwheel={() => (userScrolledAt = Date.now())}
	onpointerdown={(e) => {
		if (e.target === e.currentTarget || (e.target as HTMLElement).classList.contains('content')) app.selection = [];
	}}
>
	<div class="content" bind:this={content}>
		{#if m.steps.length === 0}
			<EmptyChain onadd={(anchor) => openAdd(anchor, { end: true })} />
		{:else}
			<StepList steps={m.steps} {ctx} />
		{/if}

		{#if shuttle}
			<span class="shuttle" style:top="{shuttle.top}px" style:height="{shuttle.height}px" style:left="{shuttle.left}px" aria-hidden="true"></span>
		{/if}
		{#if drag?.line}
			<span class="drop-line" style:top="{drag.line.top}px" style:left="{drag.line.left}px" style:width="{drag.line.width}px" aria-hidden="true"></span>
		{/if}
	</div>
</div>

{#if app.selection.length > 1}
	{@const n = tree.rootsOf(m.steps, app.selection).length}
	<div class="selection-bar" role="toolbar" aria-label="Selected steps">
		<span class="count">{plural(n, 'step')} selected</span>
		<button
			class="btn small quiet"
			onclick={() => {
				let loop: string | null = null;
				app.editSteps((s) => (loop = tree.wrapInRepeat(s, app.selection)));
				if (loop) selectOnly(loop);
				else app.toast('Steps in different loops can’t be looped together. Select steps side by side.', 'info');
			}}><Repeat size={14} /> Loop them <span class="kbd">Ctrl G</span></button
		>
		<button
			class="btn small quiet"
			onclick={() => {
				let fresh: string[] = [];
				app.editSteps((s) => (fresh = tree.duplicate(s, app.selection)));
				app.selection = fresh;
			}}><Copy size={14} /> Duplicate</button
		>
		<button
			class="btn small quiet"
			onclick={() => {
				const steps = app.selection.map((id) => tree.find(m.steps, id)).filter((s): s is Step => !!s);
				const enable = steps.some((s) => !s.enabled);
				app.edit(() => steps.forEach((s) => (s.enabled = enable)));
			}}><EyeOff size={14} /> Skip</button
		>
		<button class="btn small quiet danger-text" onclick={() => remove(app.selection)}><Trash2 size={14} /> Delete</button>
		<button class="icon-btn" aria-label="Clear selection" onclick={() => (app.selection = [])}><X size={15} /></button>
	</div>
{/if}

{#if adding}
	<AddMenu anchor={adding.anchor} onpick={add} onclose={() => (adding = null)} />
{/if}

<style>
	.scroller {
		position: relative;
		height: 100%;
		overflow-y: auto;
		overflow-x: hidden;
		scrollbar-gutter: stable;
	}
	.scroller:focus-visible {
		outline: 2px solid var(--indigo);
		outline-offset: -2px;
		border-radius: var(--r);
	}
	.content {
		position: relative;
		min-height: 100%;
		padding: 4px 28px 120px 34px;
	}
	.shuttle {
		position: absolute;
		width: 4px;
		border-radius: 2px;
		background: var(--weld);
		box-shadow: 0 0 0 3px var(--weld-tint);
		transition:
			top var(--slow) var(--ease),
			left var(--slow) var(--ease),
			height var(--slow) var(--ease);
		pointer-events: none;
		z-index: 2;
	}
	.drop-line {
		position: absolute;
		height: 2px;
		border-radius: 2px;
		background: var(--indigo);
		pointer-events: none;
	}
	.drop-line::before {
		content: '';
		position: absolute;
		left: -4px;
		top: -3px;
		width: 8px;
		height: 8px;
		border-radius: 50%;
		background: var(--indigo);
	}
	.selection-bar {
		position: absolute;
		left: 50%;
		bottom: 18px;
		translate: -50% 0;
		display: flex;
		align-items: center;
		gap: 4px;
		padding: 5px 6px 5px 14px;
		border-radius: var(--r-lg);
		background: var(--card);
		border: 1px solid var(--line-2);
		box-shadow: var(--shadow-pop);
		white-space: nowrap;
		animation: rise var(--fast) var(--ease);
		z-index: 5;
	}
	@keyframes rise {
		from {
			opacity: 0;
			translate: -50% 6px;
		}
	}
	.selection-bar .count {
		font-weight: 600;
		margin-right: 6px;
	}
	.selection-bar .kbd {
		height: 18px;
		font-size: 11px;
	}
	.danger-text:hover {
		color: var(--madder) !important;
	}
</style>
