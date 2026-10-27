<script lang="ts">
	import { Settings, TriangleAlert } from '@lucide/svelte';
	import { app } from '$lib/app.svelte';
	import { formatClock, formatCount, plural } from '$lib/format';
	import Keycaps from './Keycaps.svelte';

	const run = $derived(app.progress);
	const rec = $derived(app.record);
	const failing = $derived(app.hotkeys.filter((h) => h.error && h.action.type !== 'macro'));
	const legend = $derived(
		[
			{ h: app.hotkeyFor('runToggle'), label: 'run / stop' },
			{ h: app.hotkeyFor('pause'), label: 'pause' },
			{ h: app.hotkeyFor('recordToggle'), label: 'record' }
		].filter((x) => x.h && !x.h.error && x.h.keys)
	);
</script>

<footer class="status" class:running={!!run} class:recording={app.recording}>
	<span class="state" aria-live="polite">
		{#if run}
			<i class="lamp run"></i>
			{#if run.phase === 'countdown'}
				Starting <strong>{run.macroName}</strong> in {Math.ceil(run.countdownMs / 1000)}…
			{:else}
				<strong>{run.phase === 'paused' ? 'Paused' : 'Running'}</strong>
				<span class="sep">·</span>{run.macroName}
				<span class="sep">·</span>cycle {formatCount(run.cycle)}{run.cycles ? ` of ${formatCount(run.cycles)}` : ''}
				<span class="sep">·</span>{formatClock(run.elapsedMs)}
				<span class="sep">·</span>{plural(run.actions, 'action')}
			{/if}
		{:else if rec.phase === 'countdown'}
			<i class="lamp rec"></i>Recording in {Math.ceil(rec.countdownMs / 1000)}…
		{:else if rec.phase === 'recording'}
			<i class="lamp rec"></i><strong>Recording</strong><span class="sep">·</span>{formatClock(rec.elapsedMs)}<span class="sep">·</span>{plural(rec.events, 'event')}<span class="sep">·</span>Esc or {app.hotkeyFor('recordToggle')?.keys ?? 'F9'} ends
		{:else}
			<i class="lamp"></i>Ready
		{/if}
	</span>

	{#if run?.warning}
		<span class="warn" role="alert"><TriangleAlert size={14} />{run.warning}</span>
	{:else if failing.length}
		<span class="warn" role="alert"><TriangleAlert size={14} />{failing[0].error}. Change it in Settings.</span>
	{/if}

	<span class="legend">
		{#each legend as { h, label } (label)}
			<span class="hk"><Keycaps combo={h!.keys} size="small" />{label}</span>
		{/each}
		{#if run}<span class="hk"><Keycaps combo="Esc" size="small" />stop</span>{/if}
		<button class="icon-btn" aria-label="Settings" title="Settings (Ctrl+,)" onclick={() => (app.settingsOpen = true)}>
			<Settings size={15} />
		</button>
	</span>
</footer>

<style>
	.status {
		display: flex;
		align-items: center;
		gap: 16px;
		height: 36px;
		padding: 0 10px 0 16px;
		background: var(--ground-2);
		border-top: 1px solid var(--line);
		color: var(--ink-2);
		font-size: 13px;
		white-space: nowrap;
		min-width: 0;
	}
	.state {
		display: flex;
		align-items: center;
		gap: 4px;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.state strong {
		color: var(--ink);
		font-weight: 600;
	}
	.running .state strong {
		color: var(--weld);
	}
	.recording .state strong {
		color: var(--madder);
	}
	.sep {
		color: var(--ink-3);
		margin: 0 4px;
	}
	.lamp {
		width: 7px;
		height: 7px;
		border-radius: 50%;
		margin-right: 6px;
		background: var(--woad);
	}
	.lamp.run {
		background: var(--weld);
	}
	.lamp.rec {
		background: var(--madder);
		animation: blink 1.2s steps(2, start) infinite;
	}
	@keyframes blink {
		to {
			opacity: 0.3;
		}
	}
	.warn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		color: var(--madder);
		font-weight: 600;
		overflow: hidden;
		text-overflow: ellipsis;
		min-width: 0;
	}
	.legend {
		margin-left: auto;
		display: flex;
		align-items: center;
		gap: 14px;
	}
	.hk {
		display: inline-flex;
		align-items: center;
		gap: 6px;
	}
	@media (max-width: 980px) {
		.hk {
			display: none;
		}
	}
</style>
