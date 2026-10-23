<script lang="ts">
	interface Props {
		checked: boolean;
		label: string;
		hint?: string;
		onchange: (checked: boolean) => void;
	}
	let { checked, label, hint, onchange }: Props = $props();
	const id = `sw-${Math.random().toString(36).slice(2, 8)}`;
</script>

<div class="row">
	<span class="text">
		<label for={id}>{label}</label>
		{#if hint}<span class="hint" id="{id}-hint">{hint}</span>{/if}
	</span>
	<button
		{id}
		class="switch"
		class:on={checked}
		role="switch"
		aria-label={label}
		aria-checked={checked}
		aria-describedby={hint ? `${id}-hint` : undefined}
		onclick={() => onchange(!checked)}
	>
		<span class="knob"></span>
	</button>
</div>

<style>
	.row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		padding: 10px 0;
	}
	.text {
		display: grid;
		gap: 2px;
	}
	label {
		font-weight: 600;
		cursor: pointer;
	}
	.hint {
		color: var(--ink-2);
		font-size: 13px;
	}
	.switch {
		position: relative;
		flex-shrink: 0;
		width: 40px;
		height: 22px;
		border-radius: 999px;
		background: var(--line-2);
		transition: background var(--fast) var(--ease);
	}
	.switch.on {
		background: var(--indigo-strong);
	}
	.knob {
		position: absolute;
		top: 3px;
		left: 3px;
		width: 16px;
		height: 16px;
		border-radius: 50%;
		background: #fff;
		box-shadow: 0 1px 2px rgb(0 0 0 / 0.3);
		transition: translate var(--fast) var(--ease);
	}
	.on .knob {
		translate: 18px 0;
	}
</style>
