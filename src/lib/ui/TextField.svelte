<script lang="ts">
	import { tick } from 'svelte';
	import { textSegments } from '$lib/format';

	interface Props {
		value: string;
		label: string;
		placeholder?: string;
		oninput: (value: string) => void;
	}
	let { value, label, placeholder = '', oninput }: Props = $props();
	let editing = $state(false);
	let input = $state<HTMLInputElement | null>(null);

	// At rest, whitespace you couldn't see is drawn as keys ([Space] ×3, [Enter]) like
	// any other key. While editing, newlines and tabs show as ⏎ and ⇥ in the one-line field.
	const segments = $derived(textSegments(value));
	const editText = $derived(value.replace(/\n/g, '⏎').replace(/\t/g, '⇥'));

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
	<button class="text face" aria-label="{label}: {value}. Press to edit." onclick={edit} onfocus={edit}>
		{#each segments as seg, i (i)}
			{#if 'key' in seg}<span class="kbd">{seg.key}</span>{#if seg.count > 1}<span class="times">×{seg.count}</span>{/if}{:else}<span class="words">{seg.text}</span>{/if}
		{/each}
	</button>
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
	.text:hover,
	.text:focus {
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
		max-width: 42ch;
		overflow: hidden;
		white-space: pre;
		text-align: left;
	}
	.words {
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.times {
		color: var(--ink-3);
		font-size: 12px;
	}
</style>
