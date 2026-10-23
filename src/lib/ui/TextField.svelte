<script lang="ts">
	import { tick } from 'svelte';
	import { textSegments, type Segment } from '$lib/format';
	import NumberField from './NumberField.svelte';

	interface Props {
		value: string;
		label: string;
		placeholder?: string;
		oninput: (value: string) => void;
	}
	let { value, label, placeholder = '', oninput }: Props = $props();
	let editing = $state(false);
	let input = $state<HTMLInputElement | null>(null);

	// At rest, whitespace you couldn't see is drawn as keys ([Space] ×3, [Enter]), and each
	// count is a number you can change. While editing, newlines and tabs show as ⏎ and ⇥.
	const segments = $derived(textSegments(value));
	const editText = $derived(value.replace(/\n/g, '⏎').replace(/\t/g, '⇥'));

	const CHAR = { Space: ' ', Enter: '\n', Tab: '\t' } as const;

	function join(segs: Segment[]): string {
		return segs.map((s) => ('key' in s ? CHAR[s.key].repeat(s.count) : s.text)).join('');
	}

	function setCount(i: number, count: number) {
		const segs = segments.map((s, j) => (j === i && 'key' in s ? { ...s, count } : s));
		oninput(join(segs));
	}

	async function edit() {
		editing = true;
		await tick();
		input?.focus();
		input?.select();
	}
</script>

{#if editing || !value}
	<input
		bind:this={input}
		class="text"
		aria-label={label}
		spellcheck="false"
		{placeholder}
		value={editText}
		style:width="{Math.min(42, Math.max(8, editText.length + 1))}ch"
		onfocus={() => (editing = true)}
		onblur={() => (editing = false)}
		oninput={(e) => oninput((e.currentTarget as HTMLInputElement).value.replace(/⏎/g, '\n').replace(/⇥/g, '\t'))}
		onkeydown={(e) => {
			if (e.key === 'Enter' || e.key === 'Escape') (e.currentTarget as HTMLInputElement).blur();
		}}
	/>
{:else}
	<span class="text face">
		{#each segments as seg, i (i)}
			{#if 'key' in seg}
				<button class="seg" aria-label="Edit {label.toLowerCase()}" onclick={edit}><span class="kbd">{seg.key}</span></button>
				{#if seg.count > 1 || segments.length === 1}<span class="times">×<NumberField value={seg.count} label="How many {seg.key === 'Space' ? 'spaces' : seg.key === 'Enter' ? 'line breaks' : 'tabs'}" min={1} max={10_000} onchange={(n) => setCount(i, n)} /></span>{/if}
			{:else}
				<button class="seg words" aria-label="Edit {label.toLowerCase()}: {seg.text}" onclick={edit}>{seg.text}</button>
			{/if}
		{/each}
	</span>
{/if}

<style>
	.text {
		font: inherit;
		font-weight: 600;
		background: transparent;
		border: 0;
		border-bottom: 1.5px solid var(--indigo);
		border-radius: 3px 3px 0 0;
		padding: 0 3px;
		margin: 0 1px;
		color: var(--ink);
		transition: background var(--fast) var(--ease);
	}
	input.text:hover,
	input.text:focus {
		background: var(--indigo-tint);
		outline: none;
	}
	.text::placeholder {
		color: var(--ink-3);
		font-weight: 400;
	}
	.face {
		display: inline-flex;
		align-items: center;
		gap: 3px;
		max-width: 46ch;
		white-space: pre;
	}
	.seg {
		display: inline-flex;
		align-items: center;
		font-weight: 600;
		border-radius: var(--r-sm);
		padding: 0 1px;
		transition: background var(--fast) var(--ease);
	}
	.seg:hover {
		background: var(--indigo-tint);
	}
	.words {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: pre;
	}
	.times {
		display: inline-flex;
		align-items: baseline;
		color: var(--ink-3);
		font-size: 12px;
	}
	/* The count's own field already draws its underline; the face's would double it. */
	.face :global(.token) {
		font-size: 13px;
	}
</style>
