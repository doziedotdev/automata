<script lang="ts">
	import { Play, Square, Pause, Undo2, Redo2, Rows3, Code, Infinity as InfinityIcon } from '@lucide/svelte';
	import { app } from '$lib/app.svelte';
	import { estimateMs } from '$lib/describe';
	import { formatDuration } from '$lib/format';
	import NumberField from './NumberField.svelte';
	import Choice from './Choice.svelte';
	import KeysField from './KeysField.svelte';
	import Ribbon from './Ribbon.svelte';

	const m = $derived(app.current!);
	const run = $derived(app.progress);
	const mine = $derived(run?.macroId === m.id);
	const runKey = $derived(app.hotkeyFor('runToggle')?.keys);
	const pauseKey = $derived(app.hotkeyFor('pause')?.keys);
	const recordKey = $derived(app.hotkeyFor('recordToggle')?.keys);
	const hotkeyError = $derived(app.hotkeys.find((h) => h.action.type === 'macro' && h.action.id === m.id)?.error ?? null);
	const estimate = $derived.by(() => {
		const ms = estimateMs(m.steps);
		if (ms === null) return 'loops until stopped';
		const scaled = ms / (m.speed || 1);
		if (scaled < 50) return 'instant';
		// Round to what a person would say: 340 ms, 4.2 s, 20 s, 3 min.
		const rounded = scaled < 1000 ? Math.round(scaled / 10) * 10 : scaled < 10_000 ? Math.round(scaled / 100) * 100 : scaled < 120_000 ? Math.round(scaled / 1000) * 1000 : Math.round(scaled / 60_000) * 60_000;
		return `about ${formatDuration(rounded)} a run`;
	});

	const SPEEDS = ['0.25', '0.5', '1', '1.5', '2', '4'].map((v) => ({ value: v, label: `${v}×` }));
</script>

<header class="head">
	<div class="title-row">
		<input
			class="name"
			aria-label="Macro name"
			value={m.name}
			spellcheck="false"
			oninput={(e) => app.edit((x) => (x.name = (e.currentTarget as HTMLInputElement).value), 'name')}
			onblur={(e) => {
				const v = (e.currentTarget as HTMLInputElement).value.trim();
				if (!v) app.edit((x) => (x.name = 'Untitled macro'));
			}}
			onkeydown={(e) => {
				if (e.key === 'Enter' || e.key === 'Escape') (e.currentTarget as HTMLInputElement).blur();
			}}
		/>

		<div class="actions">
			{#if mine && run}
				{#if run.phase === 'countdown'}
					<button class="btn" onclick={() => app.stop()}>
						Starting in {Math.ceil(run.countdownMs / 1000)}… <span class="cancel">cancel</span>
					</button>
				{:else}
					<button class="btn" onclick={() => app.togglePause()}>
						{#if run.phase === 'paused'}<Play size={15} /> Resume{:else}<Pause size={15} /> Pause{/if}
						{#if pauseKey}<span class="kbd">{pauseKey}</span>{/if}
					</button>
				{/if}
				<button class="btn danger" onclick={() => app.stop()}>
					<Square size={13} fill="currentColor" /> Stop
					{#if runKey}<span class="kbd">{runKey}</span>{/if}
				</button>
			{:else if app.recording}
				<button class="btn danger" onclick={() => app.stopRecording()}>
					<Square size={13} fill="currentColor" /> Stop recording
					{#if recordKey}<span class="kbd">{recordKey}</span> or{/if} <span class="kbd">Esc</span>
				</button>
			{:else}
				<button class="btn record" disabled={app.running} onclick={() => app.startRecording()}>
					<span class="dot" aria-hidden="true"></span> Record
					{#if recordKey}<span class="kbd">{recordKey}</span>{/if}
				</button>
				<button
					class="btn primary"
					disabled={app.running || app.recording}
					title={app.running ? 'Another macro is running' : `Run after a ${app.settings.countdownSecs} s countdown (Ctrl+Enter)`}
					onclick={() => app.run()}
				>
					<Play size={15} fill="currentColor" /> Run
					{#if runKey}<span class="kbd">{runKey}</span>{/if}
				</button>
			{/if}
		</div>
	</div>

	<div class="meta-row">
		<span class="setting">
			<span class="label">Runs</span>
			{#if m.repeat === 0}
				<button class="forever on" onclick={() => app.edit((x) => (x.repeat = 1))} title="Run a set number of times instead">
					<InfinityIcon size={15} /> until stopped
				</button>
			{:else}
				<NumberField value={m.repeat} label="Times to run" min={1} max={1_000_000} onchange={(v) => app.edit((x) => (x.repeat = v), 'repeat')} /><span>×</span>
				<button class="forever" onclick={() => app.edit((x) => (x.repeat = 0))} title="Run until stopped">
					<InfinityIcon size={15} />
				</button>
			{/if}
		</span>
		<span class="setting">
			<span class="label">at</span>
			<Choice value={String(m.speed)} label="Playback speed" options={SPEEDS} onchange={(v) => app.edit((x) => (x.speed = +v))} />
			<span class="label">speed</span>
		</span>
		<span class="setting">
			<span class="label">Hotkey</span>
			<KeysField
				value={m.hotkey ?? null}
				label="Hotkey for this macro"
				placeholder="none"
				allowModifierOnly={false}
				clearable
				error={hotkeyError}
				onchange={(v) => app.edit((x) => (x.hotkey = v))}
			/>
		</span>
		<span class="estimate">{estimate}</span>
		<!-- Saving is automatic; say so, and say loudly when it isn't working. -->
		{#if app.saveStatus === 'error'}
			<button class="save error" title={app.saveError ?? ''} onclick={() => app.retrySaves()}>Not saved · retry</button>
		{:else}
			<span class="save" aria-live="polite">{app.saveStatus === 'saving' ? 'Saving…' : 'Saved'}</span>
		{/if}

		<span class="spacer"></span>

		<button class="icon-btn" disabled={!app.canUndo} aria-label="Undo" title="Undo (Ctrl+Z)" onclick={() => app.undo()}><Undo2 size={16} /></button>
		<button class="icon-btn" disabled={!app.canRedo} aria-label="Redo" title="Redo (Ctrl+Y)" onclick={() => app.redo()}><Redo2 size={16} /></button>
		<div class="switch" role="tablist" aria-label="Editor view">
			<button role="tab" aria-selected={app.view === 'blocks'} class:on={app.view === 'blocks'} onclick={() => (app.view = 'blocks')}>
				<Rows3 size={14} /> Chain
			</button>
			<button role="tab" aria-selected={app.view === 'script'} class:on={app.view === 'script'} onclick={() => (app.view = 'script')} title="Ctrl+E">
				<Code size={14} /> Script
			</button>
		</div>
	</div>

	<Ribbon macro={m} />
</header>

<style>
	.head {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 10px;
		padding: 20px 28px 14px 34px;
	}
	.title-row {
		display: flex;
		align-items: center;
		gap: 16px;
	}
	.name {
		flex: 1;
		width: 0;
		min-width: 0;
		font: 600 24px/1.2 var(--font-display);
		letter-spacing: -0.01em;
		background: transparent;
		border: 0;
		border-radius: var(--r-sm);
		padding: 2px 6px;
		margin-left: -6px;
		transition: background var(--fast) var(--ease);
	}
	.name:hover {
		background: var(--card);
	}
	.name:focus {
		background: var(--card);
		box-shadow: 0 0 0 2px var(--indigo);
	}
	.actions {
		display: flex;
		gap: 8px;
		flex-shrink: 0;
	}
	.actions .btn {
		height: 36px;
	}
	.record .dot {
		width: 10px;
		height: 10px;
		border-radius: 50%;
		background: var(--madder);
	}
	.cancel {
		color: var(--ink-3);
		font-weight: 400;
	}
	.meta-row {
		display: flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 6px 18px;
		color: var(--ink-2);
		min-height: 30px;
	}
	.setting {
		display: inline-flex;
		align-items: baseline;
		gap: 5px;
		color: var(--ink);
	}
	.setting .label {
		color: var(--ink-2);
	}
	.forever {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		align-self: center;
		height: 24px;
		padding: 0 6px;
		border-radius: var(--r-sm);
		color: var(--ink-3);
		font-weight: 600;
		transition:
			background var(--fast) var(--ease),
			color var(--fast) var(--ease);
	}
	.forever:hover {
		background: var(--card);
		color: var(--ink);
	}
	.forever.on {
		color: var(--ink);
		border-bottom: 1.5px solid var(--indigo);
		border-radius: 3px 3px 0 0;
	}
	.estimate {
		color: var(--ink-3);
		font-size: 13px;
	}
	.save {
		color: var(--ink-3);
		font-size: 13px;
	}
	.save.error {
		color: var(--madder);
		font-weight: 700;
		text-decoration: underline;
		text-underline-offset: 3px;
	}
	.spacer {
		flex: 1;
	}
	.switch {
		display: inline-flex;
		padding: 2px;
		border-radius: var(--r);
		background: var(--ground-2);
		box-shadow: inset 0 0 0 1px var(--line);
	}
	.switch button {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 26px;
		padding: 0 10px;
		border-radius: var(--r-sm);
		color: var(--ink-2);
		font-weight: 600;
		font-size: 13px;
		transition:
			background var(--fast) var(--ease),
			color var(--fast) var(--ease);
	}
	.switch button.on {
		background: var(--card);
		color: var(--ink);
		box-shadow: var(--shadow-card);
	}
</style>
