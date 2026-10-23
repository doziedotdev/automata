<script lang="ts">
	import { Plus, Circle, Code } from '@lucide/svelte';
	import { app } from '$lib/app.svelte';
	import { parseScript } from '$lib/script';
	import Keycaps from './Keycaps.svelte';

	let { onadd }: { onadd: (anchor: HTMLElement) => void } = $props();

	const EXAMPLES = [
		'click 15x wait 15 secs click 15x',
		'repeat forever { press space; wait 45s ±5s }',
		'hold w for 2s; press shift+e; type "gg" every 40ms'
	];

	function use(text: string) {
		const r = parseScript(text);
		if (r.ok) app.editSteps((s) => s.push(...r.steps));
	}

	const record = $derived(app.hotkeyFor('recordToggle')?.keys);
</script>

<div class="empty">
	<h2>An empty chain</h2>
	<p class="lead">Every step is a card you can read and change. Start one of three ways:</p>
	<div class="ways">
		<button class="way" onclick={(e) => onadd(e.currentTarget)}>
			<Plus size={18} />
			<strong>Add a step</strong>
			<span>Pick click, wait, press, type, drag, loop… <span class="kbd">A</span></span>
		</button>
		<button class="way" onclick={() => app.startRecording()}>
			<Circle size={16} fill="currentColor" class="rec" />
			<strong>Record</strong>
			<span>Do it once; it comes back as cards. {#if record}<Keycaps combo={record} size="small" />{/if}</span>
		</button>
		<button class="way" onclick={() => (app.view = 'script')}>
			<Code size={18} />
			<strong>Write it</strong>
			<span>Type the macro as plain text. <span class="kbd">Ctrl E</span></span>
		</button>
	</div>
	<p class="try">Or start from a sentence:</p>
	<ul class="examples">
		{#each EXAMPLES as ex (ex)}
			<li><button class="example selectable" onclick={() => use(ex)}>{ex}</button></li>
		{/each}
	</ul>
</div>

<style>
	.empty {
		max-width: 680px;
		padding: 40px 0 0 6px;
	}
	h2 {
		font: 600 20px/1.3 var(--font-display);
		margin-bottom: 6px;
	}
	.lead {
		color: var(--ink-2);
		margin-bottom: 20px;
	}
	.ways {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 10px;
		margin-bottom: 28px;
	}
	.way {
		display: grid;
		gap: 6px;
		align-content: start;
		padding: 14px;
		text-align: left;
		border-radius: var(--r);
		border: 1px solid var(--line);
		background: var(--card);
		box-shadow: var(--shadow-card);
		transition:
			border-color var(--fast) var(--ease),
			background var(--fast) var(--ease);
	}
	.way:hover {
		border-color: var(--indigo);
		background: var(--card-hover);
	}
	.way :global(svg) {
		color: var(--indigo);
	}
	.way :global(.rec) {
		color: var(--madder);
	}
	.way strong {
		font-weight: 600;
	}
	.way span {
		color: var(--ink-2);
		font-size: 13px;
	}
	.try {
		color: var(--ink-3);
		font-size: 13px;
		margin-bottom: 8px;
	}
	.examples {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: 6px;
	}
	.example {
		font: 13px/1.5 var(--font-code);
		color: var(--ink);
		padding: 6px 10px;
		border-radius: var(--r);
		border: 1px solid var(--line);
		background: var(--ground-2);
		text-align: left;
		transition: border-color var(--fast) var(--ease);
	}
	.example:hover {
		border-color: var(--indigo);
	}
	@media (max-width: 1000px) {
		.ways {
			grid-template-columns: 1fr;
		}
	}
</style>
