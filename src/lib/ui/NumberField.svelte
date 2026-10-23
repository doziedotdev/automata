<script lang="ts">
	interface Props {
		value: number;
		label: string;
		min?: number;
		max?: number;
		step?: number;
		decimals?: number;
		/** Custom reading of the typed text (for example "250ms"); return null to reject. */
		parse?: (text: string) => number | null;
		onchange: (value: number) => void;
	}
	let { value, label, min = 0, max = 10_000_000, step = 1, decimals = 0, parse, onchange }: Props = $props();

	const read = (t: string): number => (parse ? (parse(t) ?? NaN) : parseFloat(t));

	let text = $state('');
	let focused = $state(false);
	$effect(() => {
		if (!focused) text = format(value);
	});

	function format(n: number) {
		return decimals ? String(+n.toFixed(decimals)) : String(Math.round(n));
	}

	function clamp(n: number) {
		const f = 10 ** decimals;
		return Math.min(max, Math.max(min, Math.round(n * f) / f));
	}

	function input() {
		// Typed units ("250ms") apply on commit, so the field doesn't jump while typing.
		if (parse && /[a-z]/i.test(text)) return;
		const n = read(text);
		if (Number.isFinite(n) && clamp(n) === n && n !== value) onchange(n);
	}

	function commit() {
		const n = read(text);
		const next = Number.isFinite(n) ? clamp(n) : value;
		if (next !== value) onchange(next);
		text = format(next);
	}

	function keydown(e: KeyboardEvent) {
		const el = e.currentTarget as HTMLInputElement;
		if (e.key === 'Enter') {
			el.blur();
		} else if (e.key === 'Escape') {
			text = format(value);
			el.blur();
			e.stopPropagation();
		} else if (e.key === 'ArrowUp' || e.key === 'ArrowDown') {
			e.preventDefault();
			const next = clamp(value + (e.key === 'ArrowUp' ? 1 : -1) * step * (e.shiftKey ? 10 : 1));
			text = format(next);
			onchange(next);
		}
	}
</script>

<input
	class="token"
	type="text"
	inputmode="decimal"
	spellcheck="false"
	aria-label={label}
	bind:value={text}
	style:width="{Math.max(1.6, text.length + 0.6)}ch"
	onfocus={(e) => {
		focused = true;
		(e.currentTarget as HTMLInputElement).select();
	}}
	onblur={() => {
		focused = false;
		commit();
	}}
	oninput={input}
	onkeydown={keydown}
/>

<style>
	.token {
		font: inherit;
		font-weight: 600;
		color: var(--ink);
		background: transparent;
		border: 0;
		border-bottom: 1.5px solid var(--indigo);
		border-radius: 3px 3px 0 0;
		padding: 0 2px;
		margin: 0 1px;
		text-align: center;
		min-width: 1.6ch;
		transition: background var(--fast) var(--ease);
	}
	.token:hover {
		background: var(--indigo-tint);
	}
	.token:focus {
		background: var(--indigo-tint);
		outline: none;
		border-bottom-width: 2px;
	}
</style>
