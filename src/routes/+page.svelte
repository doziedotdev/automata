<script lang="ts">
	import { onMount } from 'svelte';
	import { app } from '$lib/app.svelte';
	import { showMainWindow } from '$lib/api';
	import { applyTheme, followSystem } from '$lib/theme';
	import Library from '$lib/ui/Library.svelte';
	import Header from '$lib/ui/Header.svelte';
	import Chain from '$lib/ui/Chain.svelte';
	import ScriptView from '$lib/ui/ScriptView.svelte';
	import StatusBar from '$lib/ui/StatusBar.svelte';
	import Toasts from '$lib/ui/Toasts.svelte';
	import RecordReview from '$lib/ui/RecordReview.svelte';
	import SettingsSheet from '$lib/ui/SettingsSheet.svelte';
	import PickOverlay from '$lib/ui/PickOverlay.svelte';
	import Welcome from '$lib/ui/Welcome.svelte';

	let library = $state<Library | null>(null);
	let failed = $state<string | null>(null);

	onMount(() => {
		let stop = () => {};
		app
			.init()
			.then(async () => {
				await applyTheme(app.settings.theme);
				stop = followSystem(() => app.settings.theme);
			})
			.catch((e) => (failed = String(e)))
			// Show the window only once the first frame is styled: no white flash.
			.finally(() => requestAnimationFrame(() => showMainWindow()));
		return () => stop();
	});

	const showWelcome = $derived(!app.current || !app.settings.onboarded);

	function keydown(e: KeyboardEvent) {
		const ctrl = e.ctrlKey || e.metaKey;
		if (!ctrl || !app.ready) return;
		const typing = (e.target as HTMLElement).closest('input, textarea, select');
		const k = e.key.toLowerCase();
		if (k === 'z' && !typing) {
			e.preventDefault();
			if (e.shiftKey) app.redo();
			else app.undo();
		} else if (k === 'y' && !typing) {
			e.preventDefault();
			app.redo();
		} else if (k === 'enter') {
			e.preventDefault();
			if (app.progress) app.stop();
			else void app.run();
		} else if (k === 'e' && app.current) {
			e.preventDefault();
			app.view = app.view === 'blocks' ? 'script' : 'blocks';
		} else if (k === 'n') {
			e.preventDefault();
			app.createMacro();
		} else if (k === ',') {
			e.preventDefault();
			app.settingsOpen = true;
		} else if (k === 'f') {
			e.preventDefault();
			library?.focusSearch();
		}
	}
</script>

<svelte:window onkeydown={keydown} />

<div class="app">
	<Library bind:this={library} />
	<main>
		{#if failed}
			<div class="fatal" role="alert">
				<h1>Automata couldn’t start</h1>
				<p class="selectable">{failed}</p>
			</div>
		{:else if !app.ready}
			<div class="loading" aria-busy="true"></div>
		{:else if showWelcome}
			<Welcome />
		{:else}
			<Header />
			<div class="work">
				{#key app.current?.id}
					{#if app.view === 'blocks'}<Chain />{:else}<ScriptView />{/if}
				{/key}
			</div>
		{/if}
	</main>
	<StatusBar />
</div>

<Toasts />
{#if app.review}<RecordReview />{/if}
{#if app.settingsOpen}<SettingsSheet />{/if}
{#if app.pick}<PickOverlay />{/if}

<style>
	.app {
		height: 100vh;
		display: grid;
		grid-template-columns: 272px minmax(0, 1fr);
		grid-template-rows: minmax(0, 1fr) auto;
	}
	.app > :global(.status) {
		grid-column: 1 / 3;
	}
	main {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		grid-template-rows: auto minmax(0, 1fr);
		min-width: 0;
		min-height: 0;
	}
	main:has(> :global(.welcome)),
	main:has(> .fatal),
	main:has(> .loading) {
		grid-template-rows: minmax(0, 1fr);
	}
	.work {
		position: relative;
		min-height: 0;
	}
	.fatal {
		padding: 48px 34px;
		max-width: 70ch;
	}
	.fatal h1 {
		font: 600 22px/1.3 var(--font-display);
		margin-bottom: 8px;
	}
	.fatal p {
		color: var(--madder);
	}
</style>
