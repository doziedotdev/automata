<script lang="ts">
	import { CircleCheck, CircleAlert, Info, X } from '@lucide/svelte';
	import { fly } from 'svelte/transition';
	import { app } from '$lib/app.svelte';
</script>

<div class="toasts" role="status" aria-live="polite">
	{#each app.toasts as t (t.id)}
		<div class="toast {t.kind}" transition:fly={{ y: 8, duration: 180 }}>
			{#if t.kind === 'success'}<CircleCheck size={16} />{:else if t.kind === 'error'}<CircleAlert size={16} />{:else}<Info size={16} />{/if}
			<span class="msg selectable">{t.message}</span>
			{#if t.action}
				{@const action = t.action}
				<button
					class="action"
					onclick={() => {
						action.run();
						app.dismiss(t.id);
					}}>{action.label}</button
				>
			{/if}
			<button class="icon-btn" aria-label="Dismiss" onclick={() => app.dismiss(t.id)}><X size={14} /></button>
		</div>
	{/each}
</div>

<style>
	.toasts {
		position: fixed;
		left: 50%;
		bottom: 52px;
		translate: -50% 0;
		display: grid;
		gap: 8px;
		justify-items: center;
		z-index: 60;
		pointer-events: none;
		width: min(560px, calc(100vw - 40px));
	}
	.toast {
		pointer-events: auto;
		display: flex;
		align-items: center;
		gap: 10px;
		max-width: 100%;
		padding: 7px 6px 7px 14px;
		border-radius: var(--r-lg);
		background: var(--card);
		border: 1px solid var(--line-2);
		box-shadow: var(--shadow-pop);
	}
	.toast > :global(svg) {
		flex-shrink: 0;
		color: var(--ink-2);
	}
	.success > :global(svg) {
		color: var(--woad);
	}
	.error {
		border-color: var(--madder);
	}
	.error > :global(svg) {
		color: var(--madder);
	}
	.msg {
		flex: 1;
		line-height: 1.4;
	}
	.action {
		color: var(--indigo);
		font-weight: 700;
		padding: 0 6px;
	}
</style>
