<script lang="ts">
	import { app } from '$lib/app.svelte';
	import { CATEGORY, estimateMs } from '$lib/describe';
	import { walk } from '$lib/steps';
	import type { Macro, Step } from '$lib/types';

	// The macro's pattern, woven one thread per step, each as wide as its step is long
	// (on a log scale, so a 15 s wait doesn't drown a click). Idle, it shows the chain's
	// shape; during a run the shuttle weaves along it.
	let { macro }: { macro: Macro } = $props();

	const threads = $derived.by(() => {
		const out: { id: string; cat: string; weight: number; off: boolean; nested: boolean }[] = [];
		walk(macro.steps, (s: Step, depth) => {
			const ms = s.kind === 'repeat' ? 0 : (estimateMs([{ ...s, enabled: true }], (id) => app.macros.find((m) => m.id === id)) ?? 0);
			out.push({ id: s.id, cat: CATEGORY[s.kind], weight: s.kind === 'repeat' ? 0.5 : 1 + Math.log10(1 + ms / 20), off: !s.enabled, nested: depth > 0 });
		});
		return out;
	});
	const run = $derived(app.progress?.macroId === macro.id ? app.progress : null);
	const activeId = $derived(run?.calls[0]?.id ?? run?.stepId);
	const at = $derived(activeId ? threads.findIndex((t) => t.id === activeId) : -1);
	const total = $derived(threads.reduce((sum, t) => sum + t.weight, 0) || 1);
	/** Centre of the active thread, as a fraction of the ribbon. */
	const shuttleAt = $derived.by(() => {
		if (at < 0) return 0;
		let before = 0;
		for (let i = 0; i < at; i++) before += threads[i].weight;
		return (before + threads[at].weight / 2) / total;
	});
</script>

<div class="ribbon" class:running={!!run} aria-hidden="true">
	{#each threads as t, i (t.id)}
		<span class="thread {t.cat}" class:woven={run ? i <= at : true} class:off={t.off} class:nested={t.nested} style:flex-grow={t.weight}></span>
	{/each}
	{#if run && at >= 0}
		<span class="shuttle" style:left="calc(4px + {shuttleAt} * (100% - 8px))"></span>
	{/if}
</div>

<style>
	.ribbon {
		position: relative;
		display: flex;
		gap: 2px;
		height: 20px;
		padding: 3px 4px;
		border-radius: var(--r-sm);
		background: var(--ground-2);
		box-shadow: inset 0 0 0 1px var(--line);
		min-width: 0;
		overflow: hidden;
	}
	.thread {
		flex: 1 1 0;
		min-width: 3px;
		border-radius: 1.5px;
		opacity: 0.25;
		transition: opacity var(--slow) var(--ease);
	}
	.thread.woven {
		opacity: 0.8;
	}
	.running .thread.woven {
		opacity: 1;
	}
	.thread.nested {
		margin-block: 2px;
	}
	.thread.off {
		opacity: 0.1;
	}
	.mouse {
		background: var(--thread-mouse);
	}
	.motion {
		background: var(--thread-motion);
	}
	.keys {
		background: var(--thread-keys);
	}
	.time {
		background: var(--thread-time);
	}
	.loop {
		background: var(--thread-loop);
	}
	.shuttle {
		position: absolute;
		top: 0;
		bottom: 0;
		width: 5px;
		translate: -50% 0;
		border-radius: 3px;
		background: var(--weld);
		box-shadow: 0 0 0 2px var(--ground-2);
		transition: left var(--slow) var(--ease);
	}
</style>
