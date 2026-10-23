<script lang="ts">
	import { app } from '$lib/app.svelte';
	import { describe } from '$lib/describe';
	import { formatDuration, plural } from '$lib/format';
	import { walk } from '$lib/steps';
	import type { RecordOptions, Step } from '$lib/types';
	import Sheet from './Sheet.svelte';
	import Switch from './Switch.svelte';
	import Holes from './Holes.svelte';

	const summary = $derived(app.review!);
	let options = $state<RecordOptions>({
		keepMoves: app.settings.recordKeepMoves,
		keepWaits: app.settings.recordKeepWaits,
		mergeTyping: app.settings.recordMergeTyping
	});
	let preview = $state<Step[] | null>(null);
	let failed = $state<string | null>(null);

	// Re-convert whenever an option changes, so the preview is exactly what gets inserted.
	$effect(() => {
		const o = { ...options };
		app.previewRecording(o).then(
			(s) => ((preview = s), (failed = null)),
			(e) => (failed = String(e))
		);
	});

	const rows = $derived.by(() => {
		const out: { step: Step; depth: number }[] = [];
		if (preview) walk(preview, (step, depth) => out.push({ step, depth }));
		return out;
	});
	const target = $derived(app.current ? `“${app.current.name}”` : 'a new macro');
</script>

<Sheet title="Recording ready" onclose={() => app.discardRecording()} width={620}>
	<p class="summary">
		{plural(summary.events, 'input')} captured in {formatDuration(summary.durationMs)}.
		{#if preview}They become <strong>{plural(preview.length, 'step')}</strong>, added to {target}.{/if}
	</p>

	<div class="options">
		<Switch
			checked={options.keepMoves}
			label="Keep mouse movement"
			hint="Replays the path between clicks. Turn off for clean “click at X, Y” steps."
			onchange={(v) => (options.keepMoves = v)}
		/>
		<Switch
			checked={options.keepWaits}
			label="Keep pauses as recorded"
			hint="Off shortens every pause to at most a quarter second."
			onchange={(v) => (options.keepWaits = v)}
		/>
		<Switch
			checked={options.mergeTyping}
			label="Turn typing into text"
			hint="Quick key presses become one “Type …” step."
			onchange={(v) => (options.mergeTyping = v)}
		/>
	</div>

	<div class="preview" aria-label="Steps that will be added">
		{#if failed}
			<p class="error">{failed}</p>
		{:else if !preview}
			<p class="muted">Reading the recording…</p>
		{:else if !rows.length}
			<p class="muted">Nothing to add: the recording had no clicks, keys or movement.</p>
		{:else}
			<ol>
				{#each rows as { step, depth }, i (step.id)}
					<li style:padding-left="{depth * 18}px">
						<Holes kind={step.kind} />
						<span class="n">{String(i + 1).padStart(2, '0')}</span>
						<span class="text">{describe(step)}</span>
					</li>
				{/each}
			</ol>
		{/if}
	</div>

	{#snippet footer()}
		<button class="btn quiet" onclick={() => app.discardRecording()}>Discard</button>
		<button class="btn primary" data-autofocus disabled={!preview?.length} onclick={() => app.insertRecording({ ...options })}>
			Add {preview ? plural(preview.length, 'step') : 'steps'}
		</button>
	{/snippet}
</Sheet>

<style>
	.summary {
		color: var(--ink-2);
		margin-bottom: 8px;
	}
	.summary strong {
		color: var(--ink);
	}
	.options {
		border-top: 1px solid var(--line);
		border-bottom: 1px solid var(--line);
		margin-bottom: 14px;
	}
	.options :global(.row + .row) {
		border-top: 1px solid var(--line);
	}
	.preview {
		max-height: 260px;
		overflow-y: auto;
		border-radius: var(--r);
		background: var(--ground-2);
		border: 1px solid var(--line);
		padding: 6px;
	}
	ol {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	li {
		display: grid;
		grid-template-columns: 14px 24px 1fr;
		align-items: center;
		gap: 8px;
		min-height: 36px;
		padding: 4px 8px;
		border-radius: var(--r-sm);
	}
	li :global(.holes) {
		gap: 3px;
	}
	li :global(.holes i) {
		width: 6px;
		height: 6px;
	}
	.n {
		color: var(--ink-3);
		font-size: 12px;
		font-weight: 600;
	}
	.muted {
		color: var(--ink-3);
		padding: 12px;
	}
	.error {
		color: var(--madder);
		padding: 12px;
		font-weight: 600;
	}
</style>
