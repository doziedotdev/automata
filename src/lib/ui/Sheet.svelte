<script lang="ts">
	import type { Snippet } from 'svelte';
	import { X } from '@lucide/svelte';

	interface Props {
		title: string;
		onclose: () => void;
		children: Snippet;
		footer?: Snippet;
		width?: number;
	}
	let { title, onclose, children, footer, width = 560 }: Props = $props();
	let dialog = $state<HTMLDialogElement | null>(null);

	$effect(() => {
		if (!dialog) return;
		dialog.showModal();
		// Start on the action the sheet exists for, not on its close button.
		dialog.querySelector<HTMLElement>('[data-autofocus]')?.focus();
	});
</script>

<!-- A native modal dialog: focus is trapped and Esc closes it. -->
<dialog
	bind:this={dialog}
	style:width="{width}px"
	aria-label={title}
	oncancel={(e) => {
		e.preventDefault();
		onclose();
	}}
	onclick={(e) => e.target === e.currentTarget && onclose()}
	onkeydown={(e) => e.stopPropagation()}
>
	<div class="frame">
		<header>
			<h2>{title}</h2>
			<button class="icon-btn" aria-label="Close" onclick={onclose}><X size={16} /></button>
		</header>
		<div class="body">{@render children()}</div>
		{#if footer}<footer>{@render footer()}</footer>{/if}
	</div>
</dialog>

<style>
	dialog {
		max-width: calc(100vw - 48px);
		max-height: calc(100vh - 64px);
		padding: 0;
		border: 1px solid var(--line-2);
		border-radius: var(--r-lg);
		background: var(--card);
		color: var(--ink);
		box-shadow: var(--shadow-pop);
		animation: in var(--slow) var(--ease);
	}
	dialog::backdrop {
		background: rgb(6 7 12 / 0.55);
		animation: fade var(--slow) var(--ease);
	}
	@keyframes in {
		from {
			opacity: 0;
			transform: translateY(8px) scale(0.985);
		}
	}
	@keyframes fade {
		from {
			opacity: 0;
		}
	}
	.frame {
		display: grid;
		grid-template-rows: auto minmax(0, 1fr) auto;
		max-height: calc(100vh - 66px);
	}
	header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 16px 16px 8px 22px;
	}
	h2 {
		font: 600 18px/1.3 var(--font-display);
	}
	.body {
		padding: 6px 22px 18px;
		overflow-y: auto;
	}
	footer {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
		padding: 14px 18px;
		border-top: 1px solid var(--line);
		background: var(--card-hover);
		border-radius: 0 0 var(--r-lg) var(--r-lg);
	}
</style>
