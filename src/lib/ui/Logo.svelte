<script lang="ts">
	let { size = 22 }: { size?: number } = $props();
</script>

<!-- A punched card with a clipped corner, laced at the left: the Automata mark. -->
<svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
	<path class="card" d="M5 2.5h11.5L21 7v12.5a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-15a2 2 0 0 1 2-2z" />
	<circle class="hole" cx="8" cy="8" r="1.6" />
	<circle class="hole" cx="12.5" cy="12" r="1.6" />
	<circle class="hole" cx="8" cy="16" r="1.6" />
	<circle class="hole" cx="17" cy="16" r="1.6" />
	<circle class="hole run" cx="12.5" cy="16" r="1.6" />
</svg>

<style>
	.card {
		fill: var(--ink);
	}
	.hole {
		fill: var(--rail);
	}
	/* Weld means "running now", so the resting mark keeps every hole plain. */
	.run {
		fill: var(--rail);
	}
</style>
