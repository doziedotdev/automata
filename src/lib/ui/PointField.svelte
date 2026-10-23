<script lang="ts">
	import { Crosshair } from '@lucide/svelte';
	import NumberField from './NumberField.svelte';
	import { app } from '$lib/app.svelte';
	import type { Point } from '$lib/types';

	interface Props {
		value: Point | null;
		label: string;
		/** Whether "where the mouse is" (null) is allowed. */
		optional?: boolean;
		/** Relative offsets can be negative and cannot be picked on screen. */
		relative?: boolean;
		onchange: (value: Point | null) => void;
	}
	let { value, label, optional = false, relative = false, onchange }: Props = $props();

	async function pick() {
		const p = await app.pickPoint();
		if (p) onchange(p);
	}

	const min = $derived(relative ? -100_000 : -32_000);
</script>

<span class="point">
	{#if value}
		<NumberField value={value.x} label="{label} X" {min} max={100_000} onchange={(x) => onchange({ x, y: value.y })} /><span class="comma">,</span>
		<NumberField value={value.y} label="{label} Y" {min} max={100_000} onchange={(y) => onchange({ x: value.x, y })} />
	{:else}
		<button class="here" onclick={pick} title="Pick a point on screen">where the mouse is</button>
	{/if}
	{#if !relative}
		<button class="tool" onclick={pick} aria-label="Pick {label} on screen" title="Pick on screen">
			<Crosshair size={14} strokeWidth={2} />
		</button>
	{/if}
	{#if optional && value}
		<!-- Says what it does, so it can't be mistaken for "delete step". -->
		<button class="or-here" onclick={() => onchange(null)} title="Use wherever the mouse is instead of a fixed position">or where the mouse is</button>
	{/if}
</span>

<style>
	.point {
		display: inline-flex;
		align-items: baseline;
		white-space: nowrap;
	}
	.comma {
		color: var(--ink-3);
		margin-right: 2px;
	}
	.here {
		font-weight: 600;
		border-bottom: 1.5px dashed var(--indigo);
		border-radius: 3px 3px 0 0;
		padding: 0 2px;
		margin: 0 1px;
	}
	.here:hover {
		background: var(--indigo-tint);
	}
	.tool {
		display: inline-grid;
		place-items: center;
		width: 22px;
		height: 22px;
		margin-left: 2px;
		border-radius: var(--r-sm);
		color: var(--ink-3);
		align-self: center;
		transition:
			color var(--fast) var(--ease),
			background var(--fast) var(--ease);
	}
	.tool:hover {
		color: var(--ink);
		background: var(--card-hover);
	}
	.or-here {
		margin-left: 6px;
		color: var(--ink-3);
		font-size: 13px;
		text-decoration: underline;
		text-decoration-color: var(--line-2);
		text-underline-offset: 3px;
	}
	.or-here:hover {
		color: var(--ink);
	}
</style>
