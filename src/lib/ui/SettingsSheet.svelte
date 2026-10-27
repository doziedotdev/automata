<script lang="ts">
	import { app } from '$lib/app.svelte';
	import { applyTheme } from '$lib/theme';
	import type { Settings } from '$lib/types';
	import Sheet from './Sheet.svelte';
	import Switch from './Switch.svelte';
	import KeysField from './KeysField.svelte';
	import NumberField from './NumberField.svelte';

	const s = $derived(app.settings);
	const err = (type: 'runToggle' | 'pause' | 'recordToggle') => app.hotkeyFor(type)?.error ?? null;

	const HOTKEYS: { key: 'runHotkey' | 'pauseHotkey' | 'recordHotkey'; type: 'runToggle' | 'pause' | 'recordToggle'; label: string; hint: string }[] = [
		{ key: 'runHotkey', type: 'runToggle', label: 'Run or stop', hint: 'Runs the open macro; stops any run. Esc also stops.' },
		{ key: 'pauseHotkey', type: 'pause', label: 'Pause or resume', hint: 'Freezes the run where it is.' },
		{ key: 'recordHotkey', type: 'recordToggle', label: 'Record', hint: 'Starts and stops recording, even in a game. Esc also ends a recording.' }
	];

	function theme(t: Settings['theme']) {
		void app.saveSettings({ theme: t });
		void applyTheme(t);
	}
</script>

<Sheet title="Settings" onclose={() => (app.settingsOpen = false)} width={600}>
	<section>
		<h3>Hotkeys</h3>
		<p class="lead">These work everywhere, including over fullscreen games. Stop is always one key away, and Esc stops a run or ends a recording too.</p>
		{#each HOTKEYS as h (h.key)}
			<div class="line">
				<span class="text"><strong>{h.label}</strong><span>{h.hint}</span></span>
				<KeysField value={s[h.key] || null} label={h.label} allowModifierOnly={false} error={err(h.type)} onchange={(v) => app.saveSettings({ [h.key]: v ?? '' })} />
			</div>
		{/each}
	</section>

	<section>
		<h3>Running</h3>
		<div class="line">
			<span class="text">
				<strong>Countdown</strong>
				<span>Seconds to switch to your target window after pressing Run or Record here. Hotkeys start at once.</span>
			</span>
			<span class="count"><NumberField value={s.countdownSecs} label="Countdown seconds" max={30} onchange={(v) => app.saveSettings({ countdownSecs: v })} /> s</span>
		</div>
		<Switch checked={s.showHud} label="Show the run bar" hint="A small always-on-top bar shows the current step and how to stop. Clicks pass through it." onchange={(v) => app.saveSettings({ showHud: v })} />
		<Switch checked={s.minimizeWhileRecording} label="Get out of the way while recording" hint="Minimizes Automata so you can record in the app behind it." onchange={(v) => app.saveSettings({ minimizeWhileRecording: v })} />
	</section>

	<section>
		<h3>Appearance</h3>
		<div class="segmented" role="radiogroup" aria-label="Theme">
			{#each [['system', 'Match Windows'], ['dark', 'Indigo'], ['light', 'Pressboard']] as [value, label] (value)}
				<button role="radio" aria-checked={s.theme === value} class:on={s.theme === value} onclick={() => theme(value as Settings['theme'])}>{label}</button>
			{/each}
		</div>
	</section>

	<section class="about">
		<h3>About</h3>
		<p>Automata {app.version}. Input is sent the way Windows sends synthetic input; it is not hidden from games or anti-cheat. Some games forbid macros, so check before you use one online.</p>
		<p>Apps running as administrator only accept input from apps that also run as administrator.</p>
		<button class="btn small" onclick={() => app.saveSettings({ onboarded: false }).then(() => (app.settingsOpen = false))}>Show the welcome again</button>
	</section>
</Sheet>

<style>
	section {
		padding: 14px 0;
		border-top: 1px solid var(--line);
	}
	section:first-child {
		border-top: 0;
		padding-top: 0;
	}
	h3 {
		font-size: 13px;
		font-weight: 600;
		color: var(--ink-2);
		margin-bottom: 6px;
	}
	.lead {
		color: var(--ink-2);
		font-size: 13px;
		margin-bottom: 4px;
	}
	.line {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 18px;
		padding: 10px 0;
	}
	.line + .line {
		border-top: 1px solid var(--line);
	}
	.text {
		display: grid;
		gap: 2px;
	}
	.text span {
		color: var(--ink-2);
		font-size: 13px;
	}
	.count {
		white-space: nowrap;
	}
	.segmented {
		display: inline-flex;
		padding: 2px;
		border-radius: var(--r);
		background: var(--ground-2);
		box-shadow: inset 0 0 0 1px var(--line);
	}
	.segmented button {
		height: 30px;
		padding: 0 14px;
		border-radius: var(--r-sm);
		font-weight: 600;
		color: var(--ink-2);
	}
	.segmented button.on {
		background: var(--card);
		color: var(--ink);
		box-shadow: var(--shadow-card);
	}
	.about p {
		color: var(--ink-2);
		font-size: 13px;
		margin-bottom: 8px;
		max-width: 60ch;
	}
</style>
