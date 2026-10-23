<script lang="ts" generics="T extends string">
	interface Props {
		value: T;
		options: { value: T; label: string }[];
		label: string;
		onchange: (value: T) => void;
	}
	let { value, options, label, onchange }: Props = $props();
	const shown = $derived(options.find((o) => o.value === value)?.label ?? value);
</script>

<!-- A native select, dressed as an underlined word in the sentence. -->
<span class="choice">
	<span class="face" aria-hidden="true">{shown}</span>
	<select aria-label={label} {value} onchange={(e) => onchange((e.currentTarget as HTMLSelectElement).value as T)}>
		{#each options as o (o.value)}
			<option value={o.value}>{o.label}</option>
		{/each}
	</select>
</span>

<style>
	.choice {
		position: relative;
		display: inline-block;
		margin: 0 1px;
	}
	.face {
		display: inline-block;
		font-weight: 600;
		border-bottom: 1.5px solid var(--indigo);
		border-radius: 3px 3px 0 0;
		padding: 0 2px;
		transition: background var(--fast) var(--ease);
	}
	.choice:hover .face,
	.choice:focus-within .face {
		background: var(--indigo-tint);
	}
	select {
		position: absolute;
		inset: 0;
		opacity: 0;
		cursor: pointer;
		width: 100%;
		font-size: 14px;
	}
	.choice:has(select:focus-visible) {
		outline: 2px solid var(--indigo);
		outline-offset: 2px;
		border-radius: var(--r-sm);
	}
</style>
