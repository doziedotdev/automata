<script lang="ts">
	import { comboKeys } from '$lib/keys';
	let { combo, size = 'normal' }: { combo: string; size?: 'normal' | 'small' } = $props();
	const keys = $derived(comboKeys(combo));
</script>

<span class="caps" class:small={size === 'small'} aria-label={combo}>
	{#each keys as k, i (i)}
		{#if i > 0}<span class="plus" aria-hidden="true">+</span>{/if}<span class="kbd" aria-hidden="true">{k}</span>
	{/each}
</span>

<style>
	.caps {
		display: inline-flex;
		align-items: center;
		gap: 3px;
		white-space: nowrap;
	}
	.plus {
		color: var(--ink-3);
		font-size: 12px;
	}
	.small .kbd {
		height: 18px;
		font-size: 11px;
		min-width: 1.6em;
	}
</style>
