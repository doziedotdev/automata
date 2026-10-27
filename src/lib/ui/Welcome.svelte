<script lang="ts">
	import { app } from '$lib/app.svelte';
	import { parseScript } from '$lib/script';
	import Keycaps from './Keycaps.svelte';
	import Logo from './Logo.svelte';

	// First run, or an empty library: say what this is and start from something real.
	const STARTERS = [
		{
			name: 'Click, wait, click',
			text: 'click 15x every 50ms\nwait 15s\nclick 15x every 50ms',
			about: 'Fifteen quick clicks, a pause, fifteen more.'
		},
		{
			name: 'Walk forward',
			text: 'repeat 3x {\n  keydown w\n  wait 2s\n  keyup w\n  wait 500ms\n}',
			about: 'Hold W for two seconds, three times. Works in games.'
		},
		{
			name: 'Send a message',
			text: 'type "Back in five minutes" every 30ms\npress enter',
			about: 'Types a line, key by key, and sends it.'
		}
	];

	function start(s: (typeof STARTERS)[number]) {
		const r = parseScript(s.text);
		if (!r.ok) return;
		app.createMacro(s.name, r.steps);
		void app.saveSettings({ onboarded: true });
	}

	const run = $derived(app.hotkeyFor('runToggle')?.keys ?? 'F6');
	const rec = $derived(app.hotkeyFor('recordToggle')?.keys ?? 'F9');
</script>

<section class="welcome">
	<div class="mark"><Logo size={40} /></div>
	<h1>Automata</h1>
	<p class="lead">Turn repetitive clicking and typing into small programs you can read, change and loop. Every step is a card; a loop is the lacing that ties cards together.</p>

	<ol class="how">
		<li><Keycaps combo={rec} /> <span><strong>Record</strong> something once. Esc or F9 ends it, and it comes back as steps.</span></li>
		<li><span class="kbd">A</span> <span><strong>Add</strong> or edit steps. Any underlined value can change.</span></li>
		<li><Keycaps combo={run} /> <span><strong>Run</strong> and <strong>stop</strong> from anywhere, even inside a game. Esc stops too.</span></li>
	</ol>

	<h2>Start from an example</h2>
	<div class="starters">
		{#each STARTERS as s (s.name)}
			<button class="starter" onclick={() => start(s)}>
				<strong>{s.name}</strong>
				<span>{s.about}</span>
				<code>{s.text.split('\n')[0]}{s.text.includes('\n') ? ' …' : ''}</code>
			</button>
		{/each}
	</div>
	<div class="other">
		{#if app.macros.length}
			<button
				class="btn primary"
				onclick={() => {
					if (!app.current) app.select(app.macros[0].id);
					void app.saveSettings({ onboarded: true });
				}}>Back to my macros</button
			>
		{/if}
		<button class="btn" onclick={() => (app.createMacro(), app.saveSettings({ onboarded: true }))}>Start empty</button>
		<button class="btn quiet" onclick={() => app.importMacro()}>Import a shared macro</button>
	</div>
</section>

<style>
	.welcome {
		max-width: 760px;
		margin: 0 auto;
		padding: 56px 34px 40px;
		overflow-y: auto;
		height: 100%;
	}
	.mark {
		margin-bottom: 14px;
	}
	h1 {
		font: 600 30px/1.15 var(--font-display);
		letter-spacing: -0.015em;
		margin-bottom: 10px;
	}
	.lead {
		color: var(--ink-2);
		font-size: 15px;
		max-width: 60ch;
		margin-bottom: 28px;
	}
	.how {
		list-style: none;
		margin: 0 0 36px;
		padding: 0;
		display: grid;
		gap: 12px;
	}
	.how li {
		display: grid;
		grid-template-columns: 64px 1fr;
		align-items: center;
		gap: 12px;
	}
	.how li > :first-child {
		justify-self: start;
	}
	.how strong {
		font-weight: 600;
	}
	h2 {
		font-size: 13px;
		font-weight: 600;
		color: var(--ink-2);
		margin-bottom: 10px;
	}
	.starters {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 10px;
		margin-bottom: 18px;
	}
	.starter {
		display: grid;
		gap: 6px;
		align-content: start;
		padding: 14px;
		text-align: left;
		border-radius: var(--r);
		background: var(--card);
		border: 1px solid var(--line);
		box-shadow: var(--shadow-card);
		transition:
			border-color var(--fast) var(--ease),
			transform var(--fast) var(--ease);
	}
	.starter:hover {
		border-color: var(--indigo);
		transform: translateY(-1px);
	}
	.starter span {
		color: var(--ink-2);
		font-size: 13px;
	}
	.starter code {
		font: 12px/1.4 var(--font-code);
		color: var(--ink-3);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.other {
		display: flex;
		gap: 8px;
	}
	@media (max-width: 1000px) {
		.starters {
			grid-template-columns: 1fr;
		}
	}
</style>
