<script lang="ts">
	import { Crosshair } from '@lucide/svelte';
	import { app } from '$lib/app.svelte';
	import { api } from '$lib/api';
</script>

<!-- Shown in the window while picking (the window usually minimizes; the run bar takes over). -->
<div class="pick" role="dialog" aria-label="Picking a point on screen">
	<div class="panel">
		<Crosshair size={20} />
		<p><strong>Click anywhere on screen</strong> to pick that point.</p>
		<p class="coords">{app.pick?.live ? `${app.pick.live.x}, ${app.pick.live.y}` : '…'}</p>
		<button class="btn small" onclick={() => api.cancelPick()}>Cancel <span class="kbd">Esc</span></button>
	</div>
</div>

<style>
	.pick {
		position: fixed;
		inset: 0;
		display: grid;
		place-items: center;
		background: rgb(6 7 12 / 0.55);
		z-index: 70;
	}
	.panel {
		display: grid;
		justify-items: center;
		gap: 8px;
		padding: 22px 28px;
		border-radius: var(--r-lg);
		background: var(--card);
		border: 1px solid var(--line-2);
		box-shadow: var(--shadow-pop);
	}
	.panel :global(svg) {
		color: var(--indigo);
	}
	.coords {
		font: 600 20px/1 var(--font-display);
	}
</style>
