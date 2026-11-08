<script lang="ts">
	import { app } from '$lib/app.svelte';
	import { validTargets } from '$lib/chain';
	import type { Curve, MouseButton, Step } from '$lib/types';
	import { formatDuration, plural, textSegments } from '$lib/format';
	import Keycaps from './Keycaps.svelte';
	import NumberField from './NumberField.svelte';
	import DurationField from './DurationField.svelte';
	import Choice from './Choice.svelte';
	import PointField from './PointField.svelte';
	import KeysField from './KeysField.svelte';
	import TextField from './TextField.svelte';

	let { step, expanded = false }: { step: Step; expanded?: boolean } = $props();
	const targets = $derived(step.kind === 'call' && app.current ? validTargets(app.macros, app.current.id, step.id) : []);
	const callee = $derived(step.kind === 'call' ? app.macros.find((m) => m.id === step.macro_id) : undefined);

	const WHITESPACE = { Space: ' ', Enter: '\n', Tab: '\t' } as const;

	const BUTTONS: { value: MouseButton; label: string }[] = [
		{ value: 'left', label: 'left' },
		{ value: 'right', label: 'right' },
		{ value: 'middle', label: 'middle' },
		{ value: 'x1', label: 'back' },
		{ value: 'x2', label: 'forward' }
	];
	// The click sentence starts with the button, so its words are capitalised.
	const BUTTONS_LEAD = BUTTONS.map((b) => ({ ...b, label: b.label[0].toUpperCase() + b.label.slice(1) }));
	const CURVES: { value: Curve; label: string }[] = [
		{ value: 'human', label: 'like a hand' },
		{ value: 'ease', label: 'smoothly' },
		{ value: 'linear', label: 'at a steady speed' },
		{ value: 'instant', label: 'instantly' }
	];

	const set = (patch: Record<string, unknown>, field?: string) => app.set(step, patch as Partial<Step>, field);

	function samplesSpan(samples: [number, ...number[]][]): number {
		return samples.length ? samples[samples.length - 1][0] - samples[0][0] : 0;
	}
</script>

<span class="sentence">
	{#if step.kind === 'click'}
		<Choice value={step.button} label="Mouse button" options={BUTTONS_LEAD} onchange={(v) => set({ button: v })} />
		<span>click</span>
		<span class="tight"><NumberField value={step.count} label="Number of clicks" min={1} max={1_000_000} onchange={(v) => set({ count: v }, 'count')} />×</span>
		{#if step.count > 1}
			<span>every</span>
			<DurationField ms={step.interval_ms} label="Time between clicks" onchange={(v) => set({ interval_ms: v }, 'interval')} />
		{/if}
		<span>at</span>
		<PointField value={step.at} label="Click position" optional onchange={(v) => set({ at: v })} />
		<!-- Randomness is always visible: a macro must say everything it will do. -->
		{#if !expanded && step.jitter_px > 0}
			<span>wandering up to</span>
			<span class="tight"><NumberField value={step.jitter_px} label="Random offset in pixels" max={500} onchange={(v) => set({ jitter_px: v }, 'jitterpx')} />px</span>
		{/if}
		{#if !expanded && step.jitter_ms > 0 && step.count > 1}
			<span>give or take</span>
			<DurationField ms={step.jitter_ms} label="Random timing variation" max={60_000} onchange={(v) => set({ jitter_ms: v }, 'jitterms')} />
		{/if}
		{#if !expanded && step.hold_ms > 0}
			<span>held</span>
			<DurationField ms={step.hold_ms} label="Hold each click" max={60_000} onchange={(v) => set({ hold_ms: v }, 'hold')} />
		{/if}
	{:else if step.kind === 'press'}
		<span>Hold down the</span>
		<Choice value={step.button} label="Mouse button" options={BUTTONS} onchange={(v) => set({ button: v })} />
		<span>button at</span>
		<PointField value={step.at} label="Press position" optional onchange={(v) => set({ at: v })} />
	{:else if step.kind === 'release'}
		<span>Let go of the</span>
		<Choice value={step.button} label="Mouse button" options={BUTTONS} onchange={(v) => set({ button: v })} />
		<span>button</span>
	{:else if step.kind === 'scroll'}
		{@const vertical = step.dy !== 0 || step.dx === 0}
		{@const dir = vertical ? (step.dy < 0 ? 'up' : 'down') : step.dx < 0 ? 'left' : 'right'}
		{@const amount = Math.abs(vertical ? step.dy : step.dx) || 1}
		<span>Scroll</span>
		<Choice
			value={dir}
			label="Scroll direction"
			options={[
				{ value: 'down', label: 'down' },
				{ value: 'up', label: 'up' },
				{ value: 'right', label: 'right' },
				{ value: 'left', label: 'left' }
			]}
			onchange={(d) => {
				const sign = d === 'up' || d === 'left' ? -1 : 1;
				set(d === 'up' || d === 'down' ? { dy: sign * amount, dx: 0 } : { dx: sign * amount, dy: 0 });
			}}
		/>
		<NumberField
			value={amount}
			label="Wheel notches"
			min={1}
			max={1000}
			onchange={(n) => {
				const sign = dir === 'up' || dir === 'left' ? -1 : 1;
				set(vertical ? { dy: sign * n } : { dx: sign * n }, 'amount');
			}}
		/>
		<span>{amount === 1 ? 'notch' : 'notches'} at</span>
		<PointField value={step.at} label="Scroll position" optional onchange={(v) => set({ at: v })} />
	{:else if step.kind === 'move'}
		<span>Move</span>
		<Choice
			value={step.relative ? 'by' : 'to'}
			label="Move mode"
			options={[
				{ value: 'to', label: 'to' },
				{ value: 'by', label: 'by' }
			]}
			onchange={(v) => set({ relative: v === 'by', to: v === 'by' ? { x: 100, y: 0 } : step.to })}
		/>
		<PointField value={step.to} label={step.relative ? 'Offset' : 'Target'} relative={step.relative} onchange={(v) => v && set({ to: v })} />
		{#if step.curve !== 'instant'}
			<span>over</span>
			<DurationField ms={step.duration_ms} label="Move duration" max={60_000} onchange={(v) => set({ duration_ms: v }, 'duration')} />
		{/if}
		<Choice value={step.curve} label="Movement style" options={CURVES} onchange={(v) => set({ curve: v, duration_ms: v === 'instant' ? 0 : step.duration_ms || 250 })} />
	{:else if step.kind === 'drag'}
		<span>Drag with the</span>
		<Choice value={step.button} label="Mouse button" options={BUTTONS} onchange={(v) => set({ button: v })} />
		<span>button</span>
		{#if step.path?.length}
			<span>along the recorded path</span>
			<span class="fact">{plural(step.path.length, 'point')} · {formatDuration(step.duration_ms)}</span>
			<button class="inline-action" onclick={() => set({ path: undefined, curve: 'ease' })} title="Replace the recorded path with a straight, editable drag">straighten</button>
		{:else if step.relative}
			<span>by</span>
			<PointField value={step.to} label="Drag offset" relative onchange={(v) => v && set({ to: v })} />
			<span>over</span>
			<DurationField ms={step.duration_ms} label="Drag duration" max={60_000} onchange={(v) => set({ duration_ms: v }, 'duration')} />
		{:else}
			<span>from</span>
			<PointField value={step.from} label="Drag start" optional onchange={(v) => set({ from: v })} />
			<span>to</span>
			<PointField value={step.to} label="Drag end" onchange={(v) => v && set({ to: v })} />
			<span>over</span>
			<DurationField ms={step.duration_ms} label="Drag duration" max={60_000} onchange={(v) => set({ duration_ms: v }, 'duration')} />
		{/if}
	{:else if step.kind === 'path'}
		<span>Move along the recorded path</span>
		<span class="fact">{plural(step.samples.length, 'point')} · {formatDuration(samplesSpan(step.samples))}</span>
		<span>using</span>
		<Choice
			value={step.relative ? 'raw' : 'screen'}
			label="Replay mode"
			options={[
				{ value: 'screen', label: 'screen positions' },
				{ value: 'raw', label: 'raw motion (games)' }
			]}
			onchange={(v) => set({ relative: v === 'raw' })}
		/>
	{:else if step.kind === 'key'}
		<span>Press</span>
		<KeysField value={step.keys} label="Keys" onchange={(v) => v && set({ keys: v })} />
		<span class="tight"><NumberField value={step.count} label="Number of presses" min={1} max={1_000_000} onchange={(v) => set({ count: v }, 'count')} />×</span>
		{#if step.count > 1}
			<span>every</span>
			<DurationField ms={step.interval_ms} label="Time between presses" onchange={(v) => set({ interval_ms: v }, 'interval')} />
		{/if}
		{#if step.hold_ms > 0 && !expanded}
			<span>held</span>
			<DurationField ms={step.hold_ms} label="Hold each press" onchange={(v) => set({ hold_ms: v }, 'hold')} />
		{/if}
	{:else if step.kind === 'key_down'}
		<span>Hold down</span>
		<KeysField value={step.keys} label="Keys to hold" onchange={(v) => v && set({ keys: v })} />
		<span class="fact">until a matching release</span>
	{:else if step.kind === 'key_up'}
		<span>Let go of</span>
		<KeysField value={step.keys} label="Keys to release" onchange={(v) => v && set({ keys: v })} />
	{:else if step.kind === 'type'}
		{@const segs = textSegments(step.text)}
		{#if segs.length === 1 && 'key' in segs[0]}
			<!-- Text that is one key over and over reads as a key press: "Press Space 16× every 200 ms". -->
			{@const run = segs[0]}
			<span>Press</span>
			<Keycaps combo={run.key} size="small" />
			<span class="tight"><NumberField value={run.count} label="Number of presses" min={1} max={10_000} onchange={(n) => set({ text: WHITESPACE[run.key].repeat(n) }, 'count')} />×</span>
			{#if run.count > 1}
				<span>every</span>
				<DurationField ms={step.delay_ms} label="Time between presses" max={60_000} onchange={(v) => set({ delay_ms: v }, 'delay')} />
			{/if}
		{:else}
			<span>Type</span>
			<TextField value={step.text} label="Text to type" placeholder="what to type" oninput={(v) => set({ text: v }, 'text')} />
			<span>with</span>
			<DurationField ms={step.delay_ms} label="Time between keys" max={60_000} onchange={(v) => set({ delay_ms: v }, 'delay')} />
			<span>between keys</span>
		{/if}
	{:else if step.kind === 'wait'}
		<span>Wait</span>
		<DurationField ms={step.ms} label="Wait time" onchange={(v) => set({ ms: v }, 'ms')} />
		{#if step.jitter_ms > 0 || expanded}
			<span>give or take</span>
			<DurationField ms={step.jitter_ms} label="Random variation" onchange={(v) => set({ jitter_ms: v }, 'jitter')} />
		{/if}
	{:else if step.kind === 'call'}
		<span>Run macro</span>
		<Choice value={step.macro_id} label="Macro to run" options={[
			...(!callee ? [{ value: step.macro_id, label: 'Deleted macro' }] : !targets.some((m) => m.id === callee.id) ? [{ value: callee.id, label: `“${callee.name}” (invalid chain)` }] : []),
			...targets.map((m) => ({ value: m.id, label: `“${m.name}”` }))
		]} onchange={(v) => { if (targets.some((m) => m.id === v)) set({ macro_id: v }); }} />
		{#if callee?.repeat === 0}<span class="more">Until stopped; later steps will not run</span>{/if}
	{:else if step.kind === 'repeat'}
		<span>Repeat</span>
		{#if step.times > 0}
			<span class="tight"><NumberField value={step.times} label="Times to repeat" min={1} max={1_000_000} onchange={(v) => set({ times: v }, 'times')} />×</span>
			<button class="inline-action quiet" onclick={() => set({ times: 0 })} title="Repeat until you stop it">or forever</button>
		{:else}
			<button class="forever-token" onclick={() => set({ times: 3 })} title="Repeat a set number of times instead">until stopped</button>
		{/if}
	{/if}
</span>

{#if expanded}
	{#if step.kind === 'click'}
		<span class="more">
			<span>Hold each click</span>
			<DurationField ms={step.hold_ms} label="Hold each click" max={60_000} onchange={(v) => set({ hold_ms: v }, 'hold')} />
			<span class="sep">·</span>
			<span>wander up to</span>
			<NumberField value={step.jitter_px} label="Random offset in pixels" max={500} onchange={(v) => set({ jitter_px: v }, 'jitterpx')} /><span>px</span>
			{#if step.count > 1}
				<span class="sep">·</span>
				<span>vary timing ±</span>
				<DurationField ms={step.jitter_ms} label="Random timing variation" max={60_000} onchange={(v) => set({ jitter_ms: v }, 'jitterms')} />
			{/if}
		</span>
	{:else if step.kind === 'key'}
		<span class="more">
			<span>Hold each press</span>
			<DurationField ms={step.hold_ms} label="Hold each press" max={600_000} onchange={(v) => set({ hold_ms: v }, 'hold')} />
		</span>
	{:else if step.kind === 'drag' && !step.path?.length}
		<span class="more">
			<span>Move</span>
			<Choice value={step.curve} label="Drag movement style" options={CURVES.filter((c) => c.value !== 'instant')} onchange={(v) => set({ curve: v })} />
			<span class="sep">·</span>
			<Choice
				value={step.relative ? 'by' : 'to'}
				label="Drag mode"
				options={[
					{ value: 'to', label: 'between screen points' },
					{ value: 'by', label: 'by an offset (games)' }
				]}
				onchange={(v) => set({ relative: v === 'by', from: v === 'by' ? null : step.from, to: v === 'by' ? { x: 100, y: 0 } : step.to })}
			/>
		</span>
	{:else if step.kind === 'drag' && step.path?.length}
		<span class="more">
			<span>Replay using</span>
			<Choice
				value={step.relative ? 'raw' : 'screen'}
				label="Replay mode"
				options={[
					{ value: 'screen', label: 'screen positions' },
					{ value: 'raw', label: 'raw motion (games)' }
				]}
				onchange={(v) => set({ relative: v === 'raw' })}
			/>
		</span>
	{/if}
{/if}

<style>
	.sentence,
	.more {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		column-gap: 5px;
		row-gap: 4px;
		line-height: 26px;
	}
	.more {
		color: var(--ink-2);
		font-size: 13px;
		line-height: 24px;
	}
	.fact {
		color: var(--ink-3);
	}
	.sep {
		color: var(--ink-3);
	}
	.inline-action {
		color: var(--indigo);
		font-weight: 600;
		text-decoration: underline;
		text-underline-offset: 3px;
		font-size: 13px;
	}
	.inline-action.quiet {
		color: var(--ink-3);
		text-decoration-color: var(--line-2);
		font-weight: 400;
	}
	.inline-action.quiet:hover {
		color: var(--ink);
	}
	.tight {
		white-space: nowrap;
	}
	.forever-token {
		font-weight: 600;
		border-bottom: 1.5px solid var(--indigo);
		border-radius: 3px 3px 0 0;
		padding: 0 2px;
	}
	.forever-token:hover {
		background: var(--indigo-tint);
	}
</style>
