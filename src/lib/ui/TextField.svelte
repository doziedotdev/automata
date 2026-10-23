<script lang="ts">
	import { visibleWhitespace } from '$lib/format';

	interface Props {
		value: string;
		label: string;
		placeholder?: string;
		oninput: (value: string) => void;
	}
	let { value, label, placeholder = '', oninput }: Props = $props();
	let focused = $state(false);

	// Newlines and tabs can't live in a one-line field: they show as ⏎ and ⇥ while editing.
	// When not editing, spaces that would otherwise be invisible (leading, trailing,
	// doubled, or text that is only spaces) show as ␣.
	const editing = $derived(value.replace(/\n/g, '⏎').replace(/\t/g, '⇥'));
	const shown = $derived(focused ? editing : visibleWhitespace(value));
</script>

<input
	class="text"
	aria-label={label}
	spellcheck="false"
	{placeholder}
	value={shown}
	style:width="{Math.min(42, Math.max(8, shown.length + 1))}ch"
	onfocus={() => (focused = true)}
	onblur={() => (focused = false)}
	oninput={(e) => oninput((e.currentTarget as HTMLInputElement).value.replace(/⏎/g, '\n').replace(/⇥/g, '\t'))}
	onkeydown={(e) => {
		if (e.key === 'Enter' || e.key === 'Escape') (e.currentTarget as HTMLInputElement).blur();
	}}
/>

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
</style>
