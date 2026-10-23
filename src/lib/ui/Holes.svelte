<script lang="ts">
	import { CATEGORY, HOLES } from '$lib/describe';
	import type { Kind } from '$lib/types';
	let { kind }: { kind: Kind } = $props();
	const holes = $derived(HOLES[CATEGORY[kind]]);
</script>

<!-- Three punch positions: mouse, keyboard, time. A step's kind is its pattern. -->
<span class="holes" aria-hidden="true">
	{#each holes as punched, i (i)}
		<i class:punched></i>
	{/each}
</span>

<style>
	.holes {
		display: grid;
		gap: 5px;
		justify-items: center;
	}
	i {
		display: block;
		width: 8px;
		height: 8px;
		border-radius: 50%;
		box-shadow: inset 0 0 0 1.5px var(--hole-rim);
	}
	i.punched {
		background: var(--hole);
		box-shadow:
			inset 0 1.5px 2px rgb(0 0 0 / 0.55),
			0 0 0 1px var(--hole-rim);
	}
</style>
