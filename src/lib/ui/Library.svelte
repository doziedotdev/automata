<script lang="ts">
	import { Plus, Download, Search, Ellipsis, Copy, Upload, Trash2 } from '@lucide/svelte';
	import { app } from '$lib/app.svelte';
	import { CATEGORY } from '$lib/describe';
	import { count, walk } from '$lib/steps';
	import { plural } from '$lib/format';
	import type { Macro } from '$lib/types';
	import Logo from './Logo.svelte';

	let query = $state('');
	let menuFor = $state<{ id: string; top: number; left: number } | null>(null);
	let search = $state<HTMLInputElement | null>(null);

	const filtered = $derived(app.macros.filter((m) => m.name.toLowerCase().includes(query.trim().toLowerCase())));

	function strip(m: Macro): string[] {
		const out: string[] = [];
		walk(m.steps, (s) => {
			if (out.length < 18) out.push(CATEGORY[s.kind]);
		});
		return out;
	}

	function runs(m: Macro): string {
		return m.repeat === 0 ? 'runs until stopped' : m.repeat === 1 ? 'runs once' : `runs ${m.repeat}×`;
	}

	/** Run a row action. Read the macro id before closing the menu: closing clears it. */
	function act(fn: (id: string) => unknown) {
		const id = menuFor?.id;
		menuFor = null;
		if (id) void fn.call(app, id);
	}

	export function focusSearch() {
		search?.focus();
	}
</script>

<aside class="rail">
	<div class="brand">
		<Logo />
		<span>Automata</span>
	</div>

	<label class="search">
		<Search size={14} />
		<input bind:this={search} bind:value={query} placeholder="Search macros" aria-label="Search macros" onkeydown={(e) => e.key === 'Escape' && (query = '')} />
	</label>

	<nav class="list" aria-label="Macros">
		{#each filtered as m (m.id)}
			{@const active = m.id === app.selectedId}
			{@const live = app.progress?.macroId === m.id}
			<div class="row" class:active>
				<button class="pick" aria-current={active ? 'page' : undefined} onclick={() => app.select(m.id)}>
					<span class="name">{m.name}</span>
					{#if m.hotkey}<span class="circled" title="Global hotkey {m.hotkey}">{m.hotkey}</span>{/if}
					<span class="meta">
						{#if live}<span class="live"><i></i>running</span>{:else}{plural(count(m.steps), 'step')} · {runs(m)}{/if}
					</span>
					<span class="strip" aria-hidden="true">
						{#each strip(m) as c, i (i)}<i class={c}></i>{/each}
					</span>
				</button>
				<button
					class="icon-btn more"
					aria-label="More actions for {m.name}"
					onclick={(e) => {
						const r = e.currentTarget.getBoundingClientRect();
						menuFor = menuFor?.id === m.id ? null : { id: m.id, top: r.bottom + 4, left: r.left };
					}}
				>
					<Ellipsis size={16} />
				</button>
			</div>
		{:else}
			<p class="none">{app.macros.length ? `No macro is called “${query}”.` : 'Your macros will be listed here.'}</p>
		{/each}
	</nav>

	<div class="foot">
		<button class="btn small" onclick={() => app.createMacro()}><Plus size={15} /> New macro</button>
		<button class="btn small quiet" onclick={() => app.importMacro()} title="Open a shared .automata.json file"><Download size={15} /> Import</button>
	</div>
</aside>

<svelte:window
	onpointerdown={(e) => {
		if (menuFor && !(e.target as HTMLElement).closest('.row-menu, .more')) menuFor = null;
	}}
	onkeydown={(e) => {
		if (menuFor && e.key === 'Escape') menuFor = null;
	}}
/>

{#if menuFor}
	<div class="row-menu" role="menu" style:top="{menuFor.top}px" style:left="{menuFor.left}px">
		<button role="menuitem" onclick={() => act(app.duplicateMacro)}><Copy size={14} /> Duplicate</button>
		<button role="menuitem" onclick={() => act(app.exportMacro)}><Upload size={14} /> Export to share…</button>
		<button role="menuitem" class="danger" onclick={() => act(app.deleteMacro)}><Trash2 size={14} /> Delete</button>
	</div>
{/if}

<style>
	.rail {
		display: grid;
		grid-template-rows: auto auto minmax(0, 1fr) auto;
		gap: 12px;
		padding: 18px 12px 12px;
		background: var(--rail);
		border-right: 1px solid var(--line);
		min-height: 0;
	}
	.brand {
		display: flex;
		align-items: center;
		gap: 9px;
		padding: 0 8px;
		font: 700 15px/1 var(--font-display);
		letter-spacing: 0.01em;
	}
	.search {
		display: flex;
		align-items: center;
		gap: 8px;
		height: 32px;
		padding: 0 10px;
		border-radius: var(--r);
		background: var(--ground-2);
		border: 1px solid var(--line);
		color: var(--ink-3);
		transition: border-color var(--fast) var(--ease);
	}
	.search:focus-within {
		border-color: var(--indigo);
	}
	.search input {
		flex: 1;
		min-width: 0;
		background: transparent;
		border: 0;
		color: var(--ink);
	}
	.search input::placeholder {
		color: var(--ink-3);
	}
	.list {
		display: grid;
		align-content: start;
		gap: 1px;
		overflow-y: auto;
		margin: 0 -4px;
		padding: 0 4px;
	}
	.row {
		position: relative;
		border-radius: var(--r);
		transition: background var(--fast) var(--ease);
	}
	.row:hover {
		background: var(--card);
	}
	.row.active {
		background: var(--card-sel);
		box-shadow: inset 0 0 0 1px var(--line-2);
	}
	.pick {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		gap: 3px 8px;
		width: 100%;
		padding: 8px 36px 9px 10px;
		text-align: left;
		border-radius: var(--r);
	}
	.name {
		font-weight: 600;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	/* An armed hotkey, circled by hand. */
	.circled {
		justify-self: end;
		align-self: center;
		padding: 0 6px;
		font-size: 11px;
		font-weight: 700;
		border: 1.5px solid var(--ink-2);
		border-radius: 52% 46% 50% 44% / 58% 50% 54% 46%;
		rotate: -4deg;
		color: var(--ink);
	}
	.meta {
		grid-column: 1 / 3;
		color: var(--ink-3);
		font-size: 12px;
	}
	.live {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		color: var(--weld);
		font-weight: 600;
	}
	.live i {
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background: var(--weld);
	}
	.strip {
		grid-column: 1 / 3;
		display: flex;
		gap: 3px;
		height: 5px;
	}
	.strip i {
		width: 5px;
		height: 5px;
		border-radius: 50%;
		opacity: 0.85;
	}
	.strip .mouse {
		background: var(--thread-mouse);
	}
	.strip .motion {
		background: var(--thread-motion);
	}
	.strip .keys {
		background: var(--thread-keys);
	}
	.strip .time {
		background: var(--thread-time);
	}
	.strip .loop {
		background: var(--thread-loop);
	}
	.more {
		position: absolute;
		right: 6px;
		top: 8px;
		opacity: 0;
	}
	.row:hover .more,
	.row.active .more,
	.more:focus-visible {
		opacity: 1;
	}
	.none {
		color: var(--ink-3);
		padding: 8px 10px;
		font-size: 13px;
	}
	.foot {
		display: flex;
		gap: 6px;
		padding-top: 8px;
		border-top: 1px solid var(--line);
	}
	.row-menu {
		position: fixed;
		z-index: 50;
		display: grid;
		min-width: 190px;
		padding: 4px;
		border-radius: var(--r-lg);
		background: var(--card);
		border: 1px solid var(--line-2);
		box-shadow: var(--shadow-pop);
		animation: pop var(--fast) var(--ease);
	}
	@keyframes pop {
		from {
			opacity: 0;
			transform: translateY(-3px);
		}
	}
	.row-menu button {
		display: flex;
		align-items: center;
		gap: 9px;
		height: 32px;
		padding: 0 10px;
		border-radius: var(--r-sm);
		text-align: left;
	}
	.row-menu button:hover {
		background: var(--card-hover);
	}
	.row-menu .danger:hover {
		background: var(--madder-tint);
		color: var(--madder);
	}
</style>
