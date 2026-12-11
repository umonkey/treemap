<script lang="ts">
	import type { Snippet } from 'svelte';

	const {
		children,
		onClick,
		backdrop = 'dim',
		blocking = true
	}: {
		children: Snippet;
		onClick?: () => void;
		backdrop?: 'dim' | 'none';
		blocking?: boolean;
	} = $props();
</script>

<div class="overlay" class:no-dim={backdrop === 'none'} class:nonblocking={!blocking}>
	{#if onClick && blocking}
		<button class="backdrop" onclick={onClick} aria-label="Dismiss"></button>
	{/if}

	{@render children()}
</div>

<style>
	.overlay {
		position: fixed;
		z-index: var(--z-dialog);

		top: 0;
		left: 0;
		right: 0;
		bottom: 0;

		background: var(--color-scrim);
		backdrop-filter: blur(2px);
		overflow: hidden;
		animation: fadeIn 0.2s ease-out;
	}

	.overlay.no-dim {
		background: transparent;
		backdrop-filter: none;
		animation: none;
	}

	.overlay.nonblocking {
		pointer-events: none;
	}

	.backdrop {
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		bottom: 0;
		width: 100%;
		height: 100%;
		background: transparent;
		border: none;
		cursor: pointer;
		padding: 0;
		margin: 0;
	}

	/** On mobile devices, reserve space for the nav bar **/
	@media screen and (max-width: 1023px) {
		.overlay {
			bottom: var(--bottom-nav-height);
		}
	}
</style>
