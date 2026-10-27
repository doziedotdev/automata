<script lang="ts">
	// The field for a macro's name. Enter commits (a refused name stays open with the reason
	// beside it), Esc cancels, leaving the field commits (a refused name is put back and the
	// reason is shown as a toast). Used in the library row and the editor header.
	import { app } from '$lib/app.svelte';

	let {
		id,
		autofocus = false,
		label = 'Macro name',
		class: cls = '',
		ondone
	}: { id: string; autofocus?: boolean; label?: string; class?: string; ondone?: () => void } = $props();

	const name = $derived(app.macros.find((m) => m.id === id)?.name ?? '');
	/** What is being typed; null while not editing, so the field follows the macro's name. */
	let draft = $state<string | null>(null);
	let error = $state<string | null>(null);
	/** Set once a commit or cancel has happened, so the blur that follows does nothing more. */
	let settled = false;
	let input = $state<HTMLInputElement | null>(null);

	$effect(() => {
		if (autofocus && input) {
			input.focus();
			input.select();
		}
	});

	function finish() {
		settled = true;
		draft = null;
		error = null;
		ondone?.();
	}

	function commit(leaving: boolean) {
		if (settled) return;
		const r = app.renameMacro(id, draft ?? name);
		if (r.ok) return finish();
		if (leaving) {
			app.toast(r.error, 'error');
			return finish();
		}
		error = r.error;
	}

	function keydown(e: KeyboardEvent) {
		if (e.key === 'Enter') {
			e.preventDefault();
			e.stopPropagation();
			commit(false);
			if (settled) input?.blur();
		} else if (e.key === 'Escape') {
			// Cancels the edit only: nothing else listening for Esc should see this press.
			e.preventDefault();
			e.stopPropagation();
			finish();
			input?.blur();
		}
	}
</script>

<span class="namefield {cls}">
	<input
		bind:this={input}
		value={draft ?? name}
		aria-label={label}
		aria-invalid={error ? 'true' : undefined}
		aria-describedby={error ? `name-error-${id}` : undefined}
		spellcheck="false"
		autocomplete="off"
		onfocus={() => (settled = false)}
		oninput={(e) => {
			draft = e.currentTarget.value;
			error = null;
			settled = false;
		}}
		onkeydown={keydown}
		onblur={() => commit(true)}
	/>
	{#if error}<span class="name-error" id="name-error-{id}" role="alert">{error}</span>{/if}
</span>

<style>
	.namefield {
		display: grid;
		min-width: 0;
		gap: 2px;
	}
	input {
		min-width: 0;
		width: 100%;
		font: inherit;
		color: inherit;
		letter-spacing: inherit;
		background: transparent;
		border: 0;
		border-radius: var(--r-sm);
		padding: 2px 6px;
		margin-left: -6px;
		transition: background var(--fast) var(--ease);
	}
	input:hover {
		background: var(--card);
	}
	input:focus {
		background: var(--card);
		box-shadow: 0 0 0 2px var(--indigo);
	}
	input[aria-invalid='true'] {
		box-shadow: 0 0 0 2px var(--madder);
	}
	.name-error {
		color: var(--madder);
		font: 600 12px/1.3 var(--font);
		letter-spacing: 0;
	}
</style>
