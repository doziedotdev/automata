<script lang="ts">
	import { flip } from 'svelte/animate';
	import { Plus } from '@lucide/svelte';
	import StepCard from './StepCard.svelte';
	import type { Step } from '$lib/types';
	import type { ChainContext } from './chain';

	let { steps, parent = null, ctx }: { steps: Step[]; parent?: Step | null; ctx: ChainContext } = $props();
</script>

<div class="list" role="group" aria-label={parent ? 'Steps inside the loop' : undefined}>
	{#each steps as step (step.id)}
		<div class="item" animate:flip={{ duration: 180 }}>
			<StepCard {step} {ctx} />
		</div>
	{/each}
	<button
		class="add"
		class:inside={!!parent}
		data-drop-end={parent ? parent.id : 'root'}
		onclick={(e) => ctx.openAdd(e.currentTarget, parent ? { inside: parent.id } : { end: true })}
	>
		<Plus size={14} strokeWidth={2.25} />
		{parent ? 'Add a step to this loop' : 'Add a step'}
	</button>
</div>

<style>
	.list {
		display: grid;
		gap: 6px;
	}
	.add {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		justify-self: start;
		height: 30px;
		padding: 0 12px 0 10px;
		border-radius: var(--r);
		border: 1px dashed var(--line-2);
		color: var(--ink-2);
		font-weight: 600;
		font-size: 13px;
		transition:
			color var(--fast) var(--ease),
			border-color var(--fast) var(--ease),
			background var(--fast) var(--ease);
	}
	.add:hover {
		color: var(--ink);
		border-color: var(--indigo);
		background: var(--indigo-tint);
	}
	.add.inside {
		height: 26px;
		font-size: 12px;
		border-color: var(--line);
	}
</style>
