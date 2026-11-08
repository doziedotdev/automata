<script lang="ts">
	import {
		MousePointerClick, Move, Hand, MousePointer2, ArrowDownUp, Keyboard, Type, ArrowDownToLine,
		ArrowUpFromLine, Timer, Repeat, Route, Workflow
	} from '@lucide/svelte';
	import type { Component } from 'svelte';
	import type { Kind } from '$lib/types';
	import { app } from '$lib/app.svelte';
	import { validTargets } from '$lib/chain';
	const canCall = $derived(!!app.current && validTargets(app.macros, app.current.id).length > 0);

	interface Props {
		anchor: DOMRect;
		onpick: (kind: Kind) => void;
		onclose: () => void;
	}
	let { anchor, onpick, onclose }: Props = $props();

	interface Item {
		kind: Kind;
		label: string;
		example: string;
		icon: Component;
		group: string;
		words: string;
	}

	// Flow comes first so Run macro sits near the top before anything has been used.
	const ITEMS: Item[] = [
		{ kind: 'call', label: 'Run macro', example: 'Run another saved macro', icon: Workflow, group: 'Flow', words: 'run macro call saved chain' },
		{ kind: 'repeat', label: 'Loop', example: 'Repeat steps 3× or forever', icon: Repeat, group: 'Flow', words: 'repeat loop forever times' },
		{ kind: 'wait', label: 'Wait', example: 'Wait 15 s, give or take', icon: Timer, group: 'Flow', words: 'wait delay sleep pause time' },
		{ kind: 'click', label: 'Click', example: 'Left click 15× every 50 ms', icon: MousePointerClick, group: 'Mouse', words: 'click tap press mouse button double' },
		{ kind: 'drag', label: 'Drag', example: 'Drag from one point to another', icon: Hand, group: 'Mouse', words: 'drag drop pull swipe' },
		{ kind: 'move', label: 'Move', example: 'Move to a point, like a hand', icon: MousePointer2, group: 'Mouse', words: 'move cursor pointer aim look' },
		{ kind: 'scroll', label: 'Scroll', example: 'Scroll down 3 notches', icon: ArrowDownUp, group: 'Mouse', words: 'scroll wheel' },
		{ kind: 'press', label: 'Hold mouse button', example: 'Hold down until a release', icon: ArrowDownToLine, group: 'Mouse', words: 'hold press down mouse button' },
		{ kind: 'release', label: 'Release mouse button', example: 'Let go of a held button', icon: ArrowUpFromLine, group: 'Mouse', words: 'release up let go mouse button' },
		{ kind: 'key', label: 'Press keys', example: 'Press Ctrl + S', icon: Keyboard, group: 'Keyboard', words: 'key press keyboard shortcut combo hotkey' },
		{ kind: 'type', label: 'Type text', example: 'Type “hello” one key at a time', icon: Type, group: 'Keyboard', words: 'type text write string message' },
		{ kind: 'key_down', label: 'Hold keys', example: 'Hold W to walk', icon: ArrowDownToLine, group: 'Keyboard', words: 'hold key down walk run sprint' },
		{ kind: 'key_up', label: 'Release keys', example: 'Let go of held keys', icon: ArrowUpFromLine, group: 'Keyboard', words: 'release key up let go' },
		{ kind: 'path', label: 'Recorded movement', example: 'Comes from recording (Esc or F9 ends it)', icon: Route, group: 'Mouse', words: 'path record movement' }
	];
	/** How many step kinds the Most used group shows. */
	const MOST_USED = 5;

	let query = $state('');
	let active = $state(0);
	let input = $state<HTMLInputElement | null>(null);
	let menu = $state<HTMLDivElement | null>(null);

	// The kinds added most often move into Most used at the top, most used first; the
	// rest keep their groups.
	const ordered = $derived.by(() => {
		const counts = app.addCounts;
		const addable = ITEMS.filter((i) => i.kind !== 'path');
		const top = addable
			.filter((i) => (counts[i.kind] ?? 0) > 0)
			.sort((a, b) => counts[b.kind]! - counts[a.kind]!)
			.slice(0, MOST_USED);
		return [...top.map((i) => ({ ...i, group: 'Most used' })), ...addable.filter((i) => !top.includes(i))];
	});
	const results = $derived(
		ordered.filter((i) => {
			const q = query.trim().toLowerCase();
			return !q || i.label.toLowerCase().includes(q) || i.words.includes(q);
		})
	);
	const groups = $derived([...new Set(results.map((r) => r.group))]);

	function pick(kind: Kind) {
		if (kind === 'call' && !canCall) return;
		app.noteAdded(kind);
		onpick(kind);
	}

	$effect(() => {
		void query;
		active = 0;
	});

	// Open below the anchor, or above it when there is no room; keep inside the window.
	const position = $derived.by(() => {
		const width = 360;
		const height = 440;
		const left = Math.min(Math.max(12, anchor.left), window.innerWidth - width - 12);
		const below = anchor.bottom + 6;
		const top = below + height > window.innerHeight - 12 ? Math.max(12, anchor.top - height - 6) : below;
		return { left, top };
	});

	$effect(() => {
		input?.focus();
	});

	function keydown(e: KeyboardEvent) {
		e.stopPropagation();
		if (e.key === 'ArrowDown') {
			e.preventDefault();
			active = (active + 1) % results.length;
		} else if (e.key === 'ArrowUp') {
			e.preventDefault();
			active = (active - 1 + results.length) % results.length;
		} else if (e.key === 'Enter') {
			e.preventDefault();
			const r = results[active];
			if (r) pick(r.kind);
		} else if (e.key === 'Escape') {
			onclose();
		}
	}

	$effect(() => {
		menu?.querySelector(`[data-index="${active}"]`)?.scrollIntoView({ block: 'nearest' });
	});
</script>

<svelte:window
	onpointerdown={(e) => {
		if (menu && !menu.contains(e.target as Node)) onclose();
	}}
/>

<div class="menu" bind:this={menu} style:left="{position.left}px" style:top="{position.top}px" role="dialog" aria-label="Add a step">
	<input
		bind:this={input}
		bind:value={query}
		class="search"
		placeholder="Add a step…  click, wait, type"
		aria-label="Search step types"
		aria-controls="add-results"
		aria-activedescendant="add-{active}"
		onkeydown={keydown}
	/>
	<div class="results" id="add-results" role="listbox">
		{#each groups as group (group)}
			<p class="group">{group}</p>
			{#each results.filter((r) => r.group === group) as item (item.kind)}
				{@const index = results.indexOf(item)}
				<button
					id="add-{index}"
					data-index={index}
					disabled={item.kind === 'call' && !canCall}
					class="item"
					class:active={index === active}
					role="option"
					aria-selected={index === active}
					onpointermove={() => (active = index)}
					onclick={() => pick(item.kind)}
				>
					<span class="icon"><item.icon size={16} strokeWidth={2} /></span>
					<span class="label">{item.label}</span>
					<span class="example">{item.kind === 'call' && !canCall ? 'Make another macro first' : item.example}</span>
				</button>
			{/each}
		{:else}
			<p class="empty">No step called “{query}”. Try click, wait, press, type, drag, loop or run macro.</p>
		{/each}
	</div>
</div>

<style>
	.menu {
		position: fixed;
		z-index: 40;
		width: 360px;
		max-height: 440px;
		display: grid;
		grid-template-rows: auto minmax(0, 1fr);
		border-radius: var(--r-lg);
		background: var(--card);
		border: 1px solid var(--line-2);
		box-shadow: var(--shadow-pop);
		overflow: hidden;
		animation: pop var(--fast) var(--ease);
	}
	@keyframes pop {
		from {
			opacity: 0;
			transform: translateY(-4px) scale(0.98);
		}
	}
	.search {
		height: 42px;
		padding: 0 14px;
		border: 0;
		border-bottom: 1px solid var(--line);
		background: transparent;
		font-size: 14px;
	}
	.search::placeholder {
		color: var(--ink-3);
	}
	.results {
		overflow-y: auto;
		padding: 6px;
	}
	.group {
		padding: 8px 8px 4px;
		color: var(--ink-3);
		font-size: 12px;
		font-weight: 600;
	}
	.item {
		display: grid;
		grid-template-columns: 26px auto 1fr;
		align-items: center;
		gap: 8px;
		width: 100%;
		height: 36px;
		padding: 0 8px;
		border-radius: var(--r);
		text-align: left;
	}
	.item.active {
		background: var(--indigo-tint);
	}
	.icon {
		display: grid;
		place-items: center;
		color: var(--ink-2);
	}
	.item.active .icon {
		color: var(--indigo);
	}
	.label {
		font-weight: 600;
		white-space: nowrap;
	}
	.example {
		color: var(--ink-3);
		font-size: 13px;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
		text-align: right;
	}
	.empty {
		padding: 16px 10px;
		color: var(--ink-2);
	}
</style>
