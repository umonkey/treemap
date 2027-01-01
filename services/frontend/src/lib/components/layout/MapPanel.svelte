<script lang="ts">
	import type { Snippet } from 'svelte';
	import CloseIcon from '$lib/icons/CloseIcon.svelte';
	import { mapBottomPadding } from '$lib/components/map/mapBottomPadding';
	import { locale } from '$lib/locale';

	const {
		title,
		header,
		children,
		onClose,
		nopadding = false,
		fullscreen = false
	}: {
		title?: string;
		header?: Snippet;
		children: Snippet;
		onClose: () => void;
		nopadding?: boolean;
		fullscreen?: boolean;
	} = $props();
</script>

<div class="panel" class:fullscreen use:mapBottomPadding>
	<div class="header">
		<div class="title">
			{#if header}
				{@render header()}
			{:else}
				{title}
			{/if}
		</div>
		<button type="button" class="close" aria-label={locale.editCancel()} onclick={onClose}>
			<CloseIcon />
		</button>
	</div>

	<div class="body" class:nopadding>
		{@render children()}
	</div>
</div>

<style>
	.panel {
		z-index: var(--z-panel);

		display: flex;
		flex-direction: column;
		gap: var(--space-sm);

		padding: 10px 12px 12px;
		line-height: 1.5em;

		position: fixed;
		top: calc(var(--map-edge) + env(safe-area-inset-top) + var(--control-size) + 8px);
		left: calc(var(--map-edge) + env(safe-area-inset-left));

		width: min(380px, calc(100vw - 32px));
		max-height: calc(
			100dvh - var(--map-edge) * 2 - env(safe-area-inset-top) - env(safe-area-inset-bottom) -
				var(--control-size) - 8px
		);
		min-height: 132px;
		box-sizing: border-box;
		background-color: var(--surface);
		backdrop-filter: var(--blur-surface);
		-webkit-backdrop-filter: var(--blur-surface);
		border-radius: var(--radius-control);
		box-shadow: var(--shadow-lg);
		overflow: hidden;
	}

	.header {
		display: flex;
		flex-direction: row;
		align-items: center;
		gap: var(--space-xs);
		flex: 0 0 auto;
	}

	.title {
		flex: 1 1 auto;
		min-width: 0;
		display: flex;
		flex-direction: row;
		align-items: center;
		gap: var(--space-sm);
		font-size: var(--text-md);
		font-weight: 700;
		line-height: 30px;

		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.close {
		flex: 0 0 26px;

		width: 26px;
		height: 26px;
		cursor: pointer;

		display: flex;
		align-items: center;
		justify-content: center;

		background-color: var(--surface-muted);
		border: none;
		border-radius: 50%;
		color: var(--text-secondary);

		:global(svg) {
			width: 18px;
			height: 18px;
		}

		&:hover {
			background-color: var(--surface-hover);
			color: var(--text-primary);
		}

		&:focus-visible {
			outline: 2px solid var(--accent);
		}
	}

	.body {
		flex: 1;
		min-height: 0;
		overflow-y: auto;

		display: flex;
		flex-direction: column;
		gap: var(--space-sm);
		padding: 0 2px;

		&.nopadding {
			padding: 0;
		}
	}

	/* Keep it narrow on large mobile devices */
	@media (min-width: 600px) and (max-width: 1023px) {
		.panel {
			width: 500px;
			left: calc((100vw - 500px) / 2);
		}
	}

	/**
	 * On mobile, the panel is a bottom sheet. The fullscreen variant covers the
	 * viewport, e.g. for a full-screen form.
	 **/
	@media screen and (max-width: 1023px) {
		.panel {
			top: auto;
			bottom: 0;
			left: 0;
			width: 100%;
			max-height: 85dvh;
			height: auto;
			min-height: var(--map-panel-height);
			border-radius: var(--radius-control) var(--radius-control) 0 0;
			padding-bottom: calc(12px + env(safe-area-inset-bottom));
			animation: slideUp 0.2s ease-out;
		}

		.panel.fullscreen {
			top: 0;
			bottom: 0;
			left: 0;
			width: 100%;
			max-height: none;
			height: 100dvh;
			border-radius: 0;
			z-index: calc(var(--z-dialog) + 1);
		}
	}

	@keyframes slideUp {
		from {
			transform: translateY(100%);
		}
		to {
			transform: translateY(0);
		}
	}
</style>
