<script lang="ts">
	import { app } from '$lib/app.svelte';
	import type { Point, Sample, Step } from '$lib/types';

	// A small, honest picture of what the step will do: where it clicks on the screen,
	// the shape of a drag, how long a wait is. Paired with every sentence.
	let { step }: { step: Step } = $props();

	const W = 64;
	const H = 36;

	function onScreen(p: Point): { x: number; y: number } {
		const s = app.screen;
		const x = ((p.x - s.left) / Math.max(1, s.width)) * W;
		const y = ((p.y - s.top) / Math.max(1, s.height)) * H;
		return { x: Math.min(W - 2, Math.max(2, x)), y: Math.min(H - 2, Math.max(2, y)) };
	}

	/** A recorded path, fitted to the frame and keeping its proportions. */
	function fit(samples: Sample[], relative: boolean): string {
		if (samples.length < 2) return '';
		let pts: [number, number][];
		if (relative) {
			let x = 0;
			let y = 0;
			pts = samples.map((s) => [(x += s[3]), (y += s[4])]);
		} else pts = samples.map((s) => [s[1], s[2]]);
		const xs = pts.map((p) => p[0]);
		const ys = pts.map((p) => p[1]);
		const [minX, maxX, minY, maxY] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
		const scale = Math.min((W - 8) / Math.max(1, maxX - minX), (H - 8) / Math.max(1, maxY - minY));
		const ox = (W - (maxX - minX) * scale) / 2;
		const oy = (H - (maxY - minY) * scale) / 2;
		// Thin out long paths; the shape survives at this size.
		const stride = Math.max(1, Math.floor(pts.length / 60));
		return pts
			.filter((_, i) => i % stride === 0 || i === pts.length - 1)
			.map(([x, y]) => `${(ox + (x - minX) * scale).toFixed(1)},${(oy + (y - minY) * scale).toFixed(1)}`)
			.join(' ');
	}

	/** Log scale: 10 ms is a sliver, 1 s about half, 10 min nearly full. */
	function waitWidth(ms: number): number {
		if (ms <= 0) return 0;
		return Math.min(1, Math.max(0.04, Math.log10(ms / 10) / Math.log10(60_000)));
	}
</script>

{#if step.kind === 'click' || step.kind === 'press' || step.kind === 'scroll'}
	<svg viewBox="0 0 {W} {H}" width={W} height={H} aria-hidden="true">
		<rect class="screen" x="0.5" y="0.5" width={W - 1} height={H - 1} rx="3" />
		{#if step.at}
			{@const p = onScreen(step.at)}
			<circle class="ring" cx={p.x} cy={p.y} r="5" />
			<circle class="dot" cx={p.x} cy={p.y} r="2" />
			{#if step.kind === 'click' && step.jitter_px > 0}
				<circle class="spread" cx={p.x} cy={p.y} r="8" />
			{/if}
		{:else}
			<path class="cursor" d="M{W / 2 - 3} {H / 2 - 7} l0 12 l3 -3 l2.5 5 l2 -1 l-2.5 -5 l4 0 z" />
		{/if}
	</svg>
{:else if step.kind === 'move'}
	<svg viewBox="0 0 {W} {H}" width={W} height={H} aria-hidden="true">
		<rect class="screen" x="0.5" y="0.5" width={W - 1} height={H - 1} rx="3" />
		{#if step.relative}
			{@const len = Math.hypot(step.to.x, step.to.y) || 1}
			<line class="path" x1={W / 2} y1={H / 2} x2={W / 2 + (step.to.x / len) * 14} y2={H / 2 + (step.to.y / len) * 10} marker-end="url(#arrow)" />
		{:else}
			{@const p = onScreen(step.to)}
			<circle class="dot" cx={p.x} cy={p.y} r="2.5" />
			<circle class="ring" cx={p.x} cy={p.y} r="5" />
		{/if}
		<defs><marker id="arrow" viewBox="0 0 6 6" refX="5" refY="3" markerWidth="5" markerHeight="5" orient="auto"><path d="M0 0 6 3 0 6z" class="head" /></marker></defs>
	</svg>
{:else if step.kind === 'drag'}
	<svg viewBox="0 0 {W} {H}" width={W} height={H} aria-hidden="true">
		<rect class="screen" x="0.5" y="0.5" width={W - 1} height={H - 1} rx="3" />
		{#if step.path?.length}
			<polyline class="path" points={fit(step.path, step.relative)} />
		{:else if !step.relative}
			{@const b = onScreen(step.to)}
			{@const a = step.from ? onScreen(step.from) : { x: W * 0.3, y: H * 0.5 }}
			<line class="path" x1={a.x} y1={a.y} x2={b.x} y2={b.y} />
			<circle class="dot" cx={a.x} cy={a.y} r="2" />
			<circle class="ring" cx={b.x} cy={b.y} r="4" />
		{:else}
			<line class="path" x1={W / 2 - 12} y1={H / 2} x2={W / 2 + 12} y2={H / 2} />
		{/if}
	</svg>
{:else if step.kind === 'path'}
	<svg viewBox="0 0 {W} {H}" width={W} height={H} aria-hidden="true">
		<rect class="screen" x="0.5" y="0.5" width={W - 1} height={H - 1} rx="3" />
		<polyline class="path" points={fit(step.samples, step.relative)} />
	</svg>
{:else if step.kind === 'wait'}
	{@const w = waitWidth(step.ms)}
	{@const j = step.ms > 0 ? waitWidth(step.ms + step.jitter_ms) - waitWidth(Math.max(1, step.ms - step.jitter_ms)) : 0}
	<svg viewBox="0 0 {W} {H}" width={W} height={H} aria-hidden="true">
		<line class="track" x1="2" y1={H / 2} x2={W - 2} y2={H / 2} />
		<line class="span" x1="2" y1={H / 2} x2={2 + w * (W - 4)} y2={H / 2} />
		{#if j > 0}
			<rect class="jitter" x={2 + (w - j / 2) * (W - 4)} y={H / 2 - 5} width={Math.max(2, j * (W - 4))} height="10" rx="2" />
		{/if}
	</svg>
{/if}

<style>
	svg {
		display: block;
		overflow: visible;
	}
	.screen {
		fill: var(--ground-2);
		stroke: var(--line);
	}
	.dot {
		fill: var(--ink);
	}
	.ring {
		fill: none;
		stroke: var(--indigo);
		stroke-width: 1.5;
	}
	.spread {
		fill: var(--indigo-tint);
		stroke: none;
	}
	.cursor {
		fill: var(--ink-2);
	}
	.path {
		fill: none;
		stroke: var(--thread-motion);
		stroke-width: 1.6;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.head {
		fill: var(--thread-motion);
	}
	.track {
		stroke: var(--line-2);
		stroke-width: 2;
		stroke-linecap: round;
	}
	.span {
		stroke: var(--thread-time);
		stroke-width: 4;
		stroke-linecap: round;
	}
	.jitter {
		fill: var(--thread-time);
		opacity: 0.3;
	}
</style>
