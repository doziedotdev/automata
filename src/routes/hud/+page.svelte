<script lang="ts">
	import { onMount } from 'svelte';
	import { api, on } from '$lib/api';
	import { describe } from '$lib/describe';
	import { find } from '$lib/steps';
	import { formatClock, formatCount, plural } from '$lib/format';
	import { applyTheme } from '$lib/theme';
	import Keycaps from '$lib/ui/Keycaps.svelte';
	import type { HotkeyStatus, Macro, Point, Progress, RecordState } from '$lib/types';

	// The run bar: a small always-on-top pill that never takes focus. During a run it is
	// click-through and shows the step in plain words plus the key that stops it.

	let mode = $state<'idle' | 'run' | 'record' | 'pick'>('idle');
	let progress = $state<Progress | null>(null);
	let record = $state<RecordState | null>(null);
	let point = $state<Point | null>(null);
	let macro = $state<Macro | null>(null);
	let hotkeys = $state<HotkeyStatus[]>([]);

	const key = (t: string) => hotkeys.find((h) => h.action.type === t && !h.error)?.keys;
	const step = $derived(macro && progress?.stepId ? find(macro.steps, progress.stepId) : null);
	const loop = $derived(progress?.loops.at(-1));
	const call = $derived(progress?.calls.at(-1));

	onMount(() => {
		document.documentElement.classList.add('hud-root');
		void applyTheme('dark');
		void api.hudState().then((s) => (hotkeys = s.hotkeys));
		const subs = [
			on('run:started', async (p) => {
				progress = p;
				mode = 'run';
				macro = await api.startedMacro();
			}),
			on('run:progress', (p) => {
				progress = p;
				mode = 'run';
			}),
			on('run:ended', () => {
				progress = null;
				if (mode === 'run') mode = 'idle';
			}),
			on('record:state', (s) => {
				record = s;
				mode = s.phase === 'idle' ? 'idle' : 'record';
			}),
			on('pick:move', (p) => {
				point = p;
				mode = 'pick';
			}),
			on('pick:done', () => {
				point = null;
				mode = 'idle';
			}),
			on('hotkeys', (h) => (hotkeys = h))
		];
		return () => subs.forEach((s) => s.then((u) => u()));
	});
</script>

<div class="pill {mode}" class:paused={progress?.phase === 'paused'}>
	{#if mode === 'run' && progress}
		{#if progress.phase === 'countdown'}
			<span class="big">{Math.ceil(progress.countdownMs / 1000)}</span>
			<span class="lines">
				<strong>Starting {progress.macroName}</strong>
				<span>Switch to your target window now.</span>
			</span>
		{:else}
			<i class="lamp"></i>
			<span class="lines">
				<strong>
					{progress.phase === 'paused' ? 'Paused' : progress.macroName}
					{#if !call && loop}<span class="dim"> · pass {formatCount(loop.iteration)}{loop.times ? `/${formatCount(loop.times)}` : ''}</span>{/if}
				</strong>
				<span class="step">{progress.warning ?? (call ? `Running “${call.macroName}”, pass ${formatCount(call.cycle)}${call.cycles ? `/${formatCount(call.cycles)}` : ''}` : step ? describe(step) : 'Running')}</span>
			</span>
			<span class="side">
				<span class="clock">{formatClock(progress.elapsedMs)}</span>
				<span class="stop"><Keycaps combo={key('runToggle') ?? 'F6'} size="small" /> or <Keycaps combo="Esc" size="small" /> stops</span>
			</span>
		{/if}
	{:else if mode === 'record' && record}
		{#if record.phase === 'countdown'}
			<span class="big rec">{Math.ceil(record.countdownMs / 1000)}</span>
			<span class="lines">
				<strong>Recording soon</strong>
				<span>Switch to the app you want to record.</span>
			</span>
		{:else}
			<i class="lamp rec"></i>
			<span class="lines">
				<strong>Recording</strong>
				<span class="step">{plural(record.events, 'input')} · {formatClock(record.elapsedMs)}</span>
			</span>
			<button class="btn small danger" onclick={() => api.stopRecording()}>
				Stop <span class="kbd">{key('recordToggle') ?? 'F9'}</span> or <span class="kbd">Esc</span>
			</button>
		{/if}
	{:else if mode === 'pick'}
		<i class="lamp pick"></i>
		<span class="lines">
			<strong>Click to pick a point</strong>
			<span class="step">Esc cancels</span>
		</span>
		<span class="clock">{point ? `${point.x}, ${point.y}` : ''}</span>
	{/if}
</div>

<style>
	:global(html.hud-root),
	:global(html.hud-root body) {
		background: transparent !important;
		overflow: hidden;
	}
	.pill {
		position: fixed;
		inset: 6px;
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 0 14px 0 16px;
		border-radius: 16px;
		background: rgb(22 25 39 / 0.96);
		border: 1px solid var(--line-2);
		box-shadow: 0 6px 18px rgb(3 4 10 / 0.5);
		color: var(--ink);
		user-select: none;
		overflow: hidden;
	}
	.pill.idle {
		opacity: 0;
	}
	/* Running doubles its edge, the same signal as the running card. */
	.pill.run:not(.paused) {
		outline: 3px double var(--weld);
		outline-offset: -5px;
	}
	.lamp {
		flex-shrink: 0;
		width: 10px;
		height: 10px;
		border-radius: 50%;
		background: var(--weld);
		box-shadow: 0 0 0 4px var(--weld-tint);
	}
	.paused .lamp {
		background: var(--ink-3);
		box-shadow: none;
	}
	.lamp.rec {
		background: var(--madder);
		box-shadow: 0 0 0 4px var(--madder-tint);
		animation: blink 1.2s steps(2, start) infinite;
	}
	.lamp.pick {
		background: var(--indigo);
		box-shadow: 0 0 0 4px var(--indigo-tint);
	}
	@keyframes blink {
		to {
			opacity: 0.35;
		}
	}
	.big {
		font: 700 34px/1 var(--font-display);
		color: var(--weld);
		min-width: 28px;
		text-align: center;
	}
	.big.rec {
		color: var(--madder);
	}
	.lines {
		display: grid;
		min-width: 0;
		flex: 1;
		line-height: 1.3;
	}
	.lines strong {
		font-weight: 600;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.lines span {
		color: var(--ink-2);
		font-size: 13px;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.dim {
		color: var(--ink-3);
		font-weight: 400;
	}
	.side {
		flex-shrink: 0;
		display: grid;
		justify-items: end;
		gap: 2px;
	}
	.clock {
		font: 600 15px/1 var(--font-display);
		font-variant-numeric: tabular-nums;
	}
	.stop {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		color: var(--ink-3);
		font-size: 12px;
	}
</style>
