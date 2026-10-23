<script lang="ts">
	import NumberField from './NumberField.svelte';
	import Choice from './Choice.svelte';

	interface Props {
		ms: number;
		label: string;
		max?: number;
		onchange: (ms: number) => void;
	}
	let { ms, label, max = 24 * 3_600_000, onchange }: Props = $props();

	type Unit = 'ms' | 's' | 'min';
	const SCALE: Record<Unit, number> = { ms: 1, s: 1000, min: 60_000 };

	function bestUnit(v: number): Unit {
		if (v >= 60_000 && v % 60_000 === 0) return 'min';
		if (v >= 1000) return 's';
		return 'ms';
	}

	// The unit sticks once chosen, so typing "0.5" in seconds does not flip to ms mid-edit.
	let chosen = $state<Unit | null>(null);
	const unit = $derived(chosen ?? bestUnit(ms));
	const amount = $derived(ms / SCALE[unit]);

	const TYPED: Record<string, Unit> = { ms: 'ms', msec: 'ms', s: 's', sec: 's', secs: 's', m: 'min', min: 'min', mins: 'min' };

	/** "250ms", "1.5s" and "2m" switch the unit; a bare number stays in the shown unit. */
	function parse(text: string): number | null {
		const m = /^\s*(\d+(?:\.\d+)?)\s*([a-z]*)\s*$/i.exec(text);
		if (!m) return null;
		if (!m[2]) return parseFloat(m[1]);
		const u = TYPED[m[2].toLowerCase()];
		if (!u) return null;
		chosen = u;
		return parseFloat(m[1]);
	}
</script>

<!-- Lock the unit while editing, so typing 320 → 3200 doesn't flip to seconds mid-number. -->
<span class="duration" onfocusin={() => (chosen ??= unit)}>
	<NumberField
		value={amount}
		{label}
		decimals={unit === 'ms' ? 0 : 2}
		max={max / SCALE[unit]}
		step={unit === 'ms' ? 10 : 1}
		{parse}
		onchange={(v) => onchange(Math.min(max, Math.round(v * SCALE[unit])))}
	/><Choice
		value={unit}
		label="{label} unit"
		options={[
			{ value: 'ms', label: 'ms' },
			{ value: 's', label: 's' },
			{ value: 'min', label: 'min' }
		]}
		onchange={(u) => {
			chosen = u;
			// Keep the number, change its meaning: "15 ms" → "15 s" is what people mean.
			onchange(Math.min(max, Math.round(amount * SCALE[u])));
		}}
	/>
</span>

<style>
	.duration {
		white-space: nowrap;
	}
</style>
