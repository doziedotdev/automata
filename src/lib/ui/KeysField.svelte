<script lang="ts">
	import { X } from '@lucide/svelte';
	import Keycaps from './Keycaps.svelte';
	import { comboFromEvent, keyFromEvent, parseCombo } from '$lib/keys';

	interface Props {
		value: string | null;
		label: string;
		placeholder?: string;
		/** Allow a lone modifier (Shift) or bare key; hotkeys want a non-modifier key. */
		allowModifierOnly?: boolean;
		error?: string | null;
		onchange: (combo: string | null) => void;
		clearable?: boolean;
	}
	let { value, label, placeholder = 'Set keys', allowModifierOnly = true, error = null, onchange, clearable = false }: Props = $props();

	let mode = $state<'idle' | 'capture' | 'type'>('idle');
	let typed = $state('');
	let typeError = $state<string | null>(null);
	let held = $state<string[]>([]);
	let button = $state<HTMLButtonElement | null>(null);
	let input = $state<HTMLInputElement | null>(null);

	function start() {
		mode = 'capture';
		held = [];
	}

	function captureKey(e: KeyboardEvent) {
		if (mode !== 'capture') return;
		e.preventDefault();
		e.stopPropagation();
		if (e.key === 'Escape' && !e.ctrlKey && !e.altKey && !e.shiftKey) {
			mode = 'idle';
			return;
		}
		const combo = comboFromEvent(e);
		if (combo) {
			onchange(combo);
			mode = 'idle';
			return;
		}
		const k = keyFromEvent(e);
		if (k && !held.includes(k)) held = [...held, k];
	}

	function captureUp(e: KeyboardEvent) {
		if (mode !== 'capture') return;
		e.preventDefault();
		// Releasing modifiers with nothing else pressed sets a modifier-only combo (Shift).
		if (allowModifierOnly && held.length && !e.ctrlKey && !e.altKey && !e.shiftKey && !e.metaKey) {
			const r = parseCombo(held.join('+'));
			if (r.ok) onchange(r.combo);
			mode = 'idle';
		}
	}

	function commitTyped() {
		if (!typed.trim()) {
			mode = 'idle';
			return;
		}
		const r = parseCombo(typed);
		if (!r.ok) {
			typeError = r.error;
			return;
		}
		onchange(r.combo);
		mode = 'idle';
	}

	$effect(() => {
		if (mode === 'capture') button?.focus();
		if (mode === 'type') input?.focus();
	});
</script>

<span class="keys" class:invalid={!!error}>
	{#if mode === 'type'}
		<input
			bind:this={input}
			class="typed"
			aria-label={label}
			placeholder="ctrl+shift+s"
			bind:value={typed}
			oninput={() => (typeError = null)}
			onkeydown={(e) => {
				e.stopPropagation();
				if (e.key === 'Enter') commitTyped();
				if (e.key === 'Escape') mode = 'idle';
			}}
			onblur={commitTyped}
		/>
		{#if typeError}<span class="err" role="alert">{typeError}</span>{/if}
	{:else}
		<button
			bind:this={button}
			class="face"
			class:capturing={mode === 'capture'}
			aria-label="{label}: {value ?? 'not set'}. Press to change."
			onclick={() => (mode === 'capture' ? (mode = 'idle') : start())}
			onkeydown={captureKey}
			onkeyup={captureUp}
			onblur={() => {
				if (mode === 'capture') mode = 'idle';
			}}
		>
			{#if mode === 'capture'}
				{#if held.length}<Keycaps combo={held.join('+')} size="small" />{:else}<span class="hint">Press keys…</span>{/if}
			{:else if value}
				<Keycaps combo={value} size="small" />
			{:else}
				<span class="hint">{placeholder}</span>
			{/if}
		</button>
		{#if mode === 'capture'}
			<button
				class="link"
				onmousedown={(e) => e.preventDefault()}
				onclick={() => {
					typed = value ?? '';
					mode = 'type';
				}}>type it</button
			>
		{:else if clearable && value}
			<button class="tool" aria-label="Remove {label.toLowerCase()}" title="Remove" onclick={() => onchange(null)}><X size={13} strokeWidth={2} /></button>
		{/if}
	{/if}
	{#if error && mode === 'idle'}<span class="err" role="alert">{error}</span>{/if}
</span>

<style>
	.keys {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		flex-wrap: wrap;
	}
	.face {
		display: inline-flex;
		align-items: center;
		min-height: 26px;
		padding: 2px 6px;
		border-radius: var(--r);
		border: 1px dashed transparent;
		transition:
			background var(--fast) var(--ease),
			border-color var(--fast) var(--ease);
	}
	.face:hover {
		background: var(--indigo-tint);
	}
	.face.capturing {
		border-color: var(--indigo);
		background: var(--indigo-tint);
	}
	.invalid .face {
		border-color: var(--madder);
	}
	.hint {
		color: var(--ink-2);
		font-weight: 600;
	}
	.typed {
		height: 26px;
		width: 14ch;
		padding: 0 8px;
		border-radius: var(--r);
		border: 1px solid var(--indigo);
		background: var(--ground-2);
		font-weight: 600;
	}
	.link {
		color: var(--indigo);
		font-size: 12px;
		font-weight: 600;
		text-decoration: underline;
		text-underline-offset: 3px;
	}
	/* Same small remove control as the point field. */
	.tool {
		display: inline-grid;
		place-items: center;
		width: 22px;
		height: 22px;
		border-radius: var(--r-sm);
		color: var(--ink-3);
		transition:
			color var(--fast) var(--ease),
			background var(--fast) var(--ease);
	}
	.tool:hover {
		color: var(--ink);
		background: var(--card-hover);
	}
	.err {
		color: var(--madder);
		font-size: 12px;
		font-weight: 600;
	}
</style>
