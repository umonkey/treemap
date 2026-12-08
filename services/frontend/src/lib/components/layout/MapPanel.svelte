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
		z-index: 2;

		display: flex;
		flex-direction: column;
		gap: var(--space-sm);

		padding: var(--space-sm) 0;
		line-height: 1.5em;

		position: fixed;
		bottom: 0;
		left: 0;

		width: 100%;
		height: var(--map-panel-height);
		min-height: 132px;
		box-sizing: border-box;
		background-color: var(--color-surface-1);
		border-right: 1px solid var(--color-border);
		border-top-left-radius: var(--radius-md);
		border-top-right-radius: var(--radius-md);
		overflow: hidden;
	}

	.header {
		display: flex;
		flex-direction: row;
		align-items: center;
		gap: var(--space-xs);
		padding: 0 var(--space-sm);
	}

	.title {
		flex: 1 1 auto;
		min-width: 0;
		display: flex;
		flex-direction: row;
		align-items: center;
		gap: var(--space-sm);
		font-size: 120%;
		line-height: 30px;

		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.close {
		flex: 0 0 30px;

		width: 30px;
		height: 30px;
		cursor: pointer;

		display: flex;
		align-items: center;
		justify-content: center;

		background-color: transparent;
		border: none;
		border-radius: var(--radius-sm);
		color: var(--color-text);
		opacity: 0.5;

		:global(svg) {
			width: 22px;
			height: 22px;
		}

		&:focus-visible {
			outline: 2px solid var(--color-border-focus);
			opacity: 1;
		}
	}

	.body {
		flex: 1;
		min-height: 0;
		overflow-y: auto;

		display: flex;
		flex-direction: column;
		gap: var(--space-sm);
		padding: 0 var(--space-sm);

		&.nopadding {
			padding: 0;
		}
	}

	/* Keep it narrow on large mobile devices */
	@media (min-width: 600px) and (max-width: 1023px) {
		.panel {
			width: 500px;
			left: calc((100vw - 500px) / 2);
			border-width: 0;
		}
	}

	/**
	 * On mobile, the panel is a bottom sheet above the navigation bar. The
	 * fullscreen variant covers the viewport, e.g. for a full-screen form.
	 **/
	@media screen and (max-width: 1023px) {
		.panel {
			bottom: var(--bottom-nav-height);
			border-width: 0;
			animation: slideUp 0.2s ease-out;
		}

		.panel.fullscreen {
			top: 0;
			bottom: 0;
			left: 0;
			width: 100%;
			height: 100dvh;
			border-radius: 0;
			z-index: calc(var(--z-mobile-nav) + 1);
		}
	}

	/**
	 * This is for desktops: dock the panel to the left, full height.
	 **/
	@media screen and (min-width: 1024px) {
		.panel {
			top: 0;
			left: 0;
			width: var(--sidebar-width-desktop);
			height: 100vh;
			border-radius: 0;
			border-right: 1px solid var(--color-sep);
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
