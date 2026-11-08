<script lang="ts">
	import { Copy, EyeOff, Eye, Plus, Trash2, Ungroup } from '@lucide/svelte';
	import { app } from '$lib/app.svelte';
	import { describe } from '$lib/describe';
	import * as tree from '$lib/steps';
	import type { Step } from '$lib/types';
	import type { ChainContext } from './chain';
	import Holes from './Holes.svelte';
	import Sentence from './Sentence.svelte';
	import Proof from './Proof.svelte';
	import StepList from './StepList.svelte';

	let { step, ctx }: { step: Step; ctx: ChainContext } = $props();

	const selected = $derived(app.selection.includes(step.id));
	const running = $derived(app.progress?.macroId === app.current?.id && (app.progress?.calls[0]?.id ?? app.progress?.stepId) === step.id);
	const call = $derived(running && step.kind === 'call' ? app.progress?.calls.at(-1) : undefined);
	const frame = $derived(step.kind === 'repeat' ? app.progress?.loops.find((f) => f.id === step.id) : undefined);
	const expanded = $derived(selected && app.selection.length === 1);
	const n = $derived(ctx.number(step.id));
</script>

<div
	class="step"
	class:selected
	class:running
	class:off={!step.enabled}
	class:loophead={step.kind === 'repeat'}
	class:ghost={ctx.dragging(step.id)}
	data-step={step.id}
	id="step-{step.id}"
	role="option"
	tabindex="-1"
	aria-selected={selected}
	aria-label="Step {n}: {describe(step, (id) => app.macros.find((m) => m.id === id))}{step.enabled ? '' : ' (skipped)'}"
	onpointerdown={(e) => ctx.pointerDown(e, step)}
>
	<button class="grip" data-grip tabindex="-1" aria-label="Drag to move step {n}" onpointerdown={(e) => ctx.gripDown(e, step)}>
		<Holes kind={step.kind} />
	</button>
	<span class="num">{String(n).padStart(2, '0')}</span>
	<div class="body">
		<Sentence {step} {expanded} />
		{#if call}<span class="call-count">Inside “{call.macroName}” · {call.cycle}/{call.cycles || '∞'}</span>{/if}
		{#if step.note}<p class="note">{step.note}</p>{/if}
	</div>
	<div class="proof"><Proof {step} /></div>
	<div class="tools">
		<button class="icon-btn" aria-label="Add a step after this one" title="Add after (A)" onclick={(e) => ctx.openAdd(e.currentTarget, { after: step.id })}>
			<Plus size={15} />
		</button>
		<button
			class="icon-btn"
			aria-label={step.enabled ? 'Skip this step' : 'Stop skipping this step'}
			title={step.enabled ? 'Skip (Ctrl+/)' : 'Include (Ctrl+/)'}
			onclick={() => app.set(step, { enabled: !step.enabled })}
		>
			{#if step.enabled}<EyeOff size={15} />{:else}<Eye size={15} />{/if}
		</button>
		<button class="icon-btn" aria-label="Duplicate this step" title="Duplicate (Ctrl+D)" onclick={() => app.editSteps((s) => tree.duplicate(s, [step.id]))}>
			<Copy size={15} />
		</button>
		{#if step.kind === 'repeat'}
			<button class="icon-btn" aria-label="Remove the loop, keep its steps" title="Unloop (Ctrl+Shift+G)" onclick={() => app.editSteps((s) => tree.unwrap(s, step.id))}>
				<Ungroup size={15} />
			</button>
		{/if}
		<button class="icon-btn danger" aria-label="Delete this step" title="Delete (Del)" onclick={() => ctx.remove([step.id])}>
			<Trash2 size={15} />
		</button>
	</div>
</div>

{#if step.kind === 'repeat'}
	<div class="loop" class:live={!!frame} class:off={!step.enabled}>
		<span class="cord" aria-hidden="true"></span>
		<span class="count" aria-label={frame ? `Pass ${frame.iteration}` : undefined}>
			{#if frame}{frame.iteration}<small>/{frame.times || '∞'}</small>{:else}{step.times ? `×${step.times}` : '∞'}{/if}
		</span>
		<StepList steps={step.steps} parent={step} {ctx} />
	</div>
{/if}

<style>
	.call-count {
		display: inline-block;
		padding: 1px 6px;
		border-radius: 999px;
		background: var(--ground);
		color: var(--weld);
		font-size: 12px;
		font-weight: 700;
	}
	.step {
		position: relative;
		display: grid;
		grid-template-columns: 26px 26px minmax(0, 1fr) 156px;
		grid-template-areas: 'grip num body proof';
		align-items: center;
		column-gap: 10px;
		min-height: 52px;
		padding: 6px 12px 6px 8px;
		border-radius: var(--r);
		background: var(--card);
		border: 1px solid var(--line);
		box-shadow: var(--shadow-card);
		transition:
			background var(--fast) var(--ease),
			border-color var(--fast) var(--ease),
			opacity var(--fast) var(--ease),
			outline-color var(--fast) var(--ease);
		outline: 3px double transparent;
		outline-offset: 2px;
		scroll-margin-block: 16px;
	}
	.step:hover {
		background: var(--card-hover);
	}
	.step.selected {
		background: var(--card-sel);
		border-color: var(--indigo);
	}
	/* Running reads by form as well as colour: the border doubles. A skipped step never runs. */
	.step.running:not(.off) {
		outline-color: var(--weld);
	}
	/* Skipped reads by form too: struck through, dashed edge. */
	.step.off {
		border-style: dashed;
		background: transparent;
		box-shadow: none;
	}
	.step.off .body :global(.sentence) {
		text-decoration: line-through;
		text-decoration-color: var(--ink-3);
		opacity: 0.6;
	}
	.step.ghost {
		opacity: 0.35;
	}
	.grip {
		grid-area: grip;
		display: grid;
		place-items: center;
		align-self: stretch;
		margin: -6px 0 -6px -8px;
		padding-left: 8px;
		cursor: grab;
		border-radius: var(--r) 0 0 var(--r);
		touch-action: none;
	}
	.grip:active {
		cursor: grabbing;
	}
	.num {
		grid-area: num;
		color: var(--ink-3);
		font-weight: 600;
		font-size: 13px;
	}
	.body {
		grid-area: body;
		min-width: 0;
		padding: 3px 0;
	}
	.note {
		color: var(--ink-3);
		font-size: 13px;
	}
	.proof {
		grid-area: proof;
		justify-self: end;
		transition: opacity var(--fast) var(--ease);
	}
	/* Tools share the proof's cell; they must sit above it (a faded proof still paints on
	   top of in-flow siblings and would swallow clicks). */
	.tools {
		position: relative;
		z-index: 1;
		grid-area: proof;
		justify-self: end;
		display: flex;
		gap: 2px;
		padding: 3px;
		border-radius: var(--r);
		background: var(--card-hover);
		box-shadow: 0 0 0 1px var(--line);
		opacity: 0;
		pointer-events: none;
		transition: opacity var(--fast) var(--ease);
	}
	.step.selected .tools {
		background: var(--card-sel);
	}
	.step:hover .tools,
	.step:focus-within .tools {
		opacity: 1;
		pointer-events: auto;
	}
	.step:hover .proof,
	.step:focus-within .proof {
		opacity: 0;
		pointer-events: none;
	}

	/* The lacing: a cord from the loop card around its body, carrying the count. */
	.loop {
		position: relative;
		margin: 6px 0 0 22px;
		padding: 2px 0 2px 34px;
	}
	.cord {
		position: absolute;
		left: 0;
		top: -10px;
		bottom: 14px;
		width: 22px;
		border: 2px solid var(--line-2);
		border-right: 0;
		border-radius: 14px 0 0 14px;
		transition: border-color var(--slow) var(--ease);
	}
	.loop.live .cord {
		border-color: var(--weld);
	}
	.loop.off .cord {
		border-style: dashed;
	}
	.count {
		position: absolute;
		left: -13px;
		top: 50%;
		translate: 0 -50%;
		min-width: 28px;
		padding: 1px 6px;
		border-radius: 999px;
		background: var(--ground);
		border: 1.5px solid var(--line-2);
		color: var(--ink-2);
		font-weight: 700;
		font-size: 12px;
		text-align: center;
		transition:
			border-color var(--slow) var(--ease),
			color var(--slow) var(--ease);
	}
	.count small {
		font-size: 11px;
		font-weight: 600;
		color: var(--ink-3);
	}
	.loop.live .count {
		border-color: var(--weld);
		color: var(--weld);
	}
</style>
