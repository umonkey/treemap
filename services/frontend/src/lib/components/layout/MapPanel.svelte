<script lang="ts">
	import type { Snippet } from 'svelte';
	import CloseIcon from '$lib/icons/CloseIcon.svelte';
	import { mapBottomPadding } from '$lib/components/map/mapBottomPadding';
	import { locale } from '$lib/locale';

	const {
		title,
		header,
		actions,
		children,
		onClose,
		nopadding = false,
		fullscreen = false,
		fixedHeight = false,
		dividedHeader = false,
		modal = false,
		modalWidth = 460,
		modalHeight,
		noScroll = false
	}: {
		title?: string;
		header?: Snippet;
		actions?: Snippet;
		children: Snippet;
		onClose: () => void;
		nopadding?: boolean;
		fullscreen?: boolean;
		fixedHeight?: boolean;
		dividedHeader?: boolean;
		modal?: boolean;
		modalWidth?: number;
		modalHeight?: number;
		noScroll?: boolean;
	} = $props();

	const handleBackdropClick = (event: MouseEvent) => {
		if (modal && event.target === event.currentTarget) {
			onClose();
		}
	};
</script>

<div
	class="panel-backdrop"
	class:modal-backdrop={modal}
	onclick={handleBackdropClick}
	role={modal ? 'dialog' : undefined}
	aria-modal={modal ? 'true' : undefined}
>
	<div
		class="panel"
		class:fullscreen
		class:fixed-height={fixedHeight}
		class:divided-header={dividedHeader}
		class:modal
		class:modal-fixed-height={!!modalHeight}
		style:--modal-width={`${modalWidth}px`}
		style:--modal-height={modalHeight ? `${modalHeight}px` : undefined}
		use:mapBottomPadding
	>
		<div class="header">
			<div class="title">
				{#if header}
					{@render header()}
				{:else}
					{title}
				{/if}
			</div>
			{#if actions}
				<div class="head-actions">
					{@render actions()}
				</div>
			{/if}
			<button type="button" class="close" aria-label={locale.editCancel()} onclick={onClose}>
				<CloseIcon />
			</button>
		</div>

		<div class="body" class:nopadding class:no-scroll={noScroll}>
			{@render children()}
		</div>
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

		width: min(360px, calc(100vw - 32px));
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
		font-size: var(--text-sm);
		font-weight: 700;
		line-height: 1.2;

		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.head-actions {
		display: flex;
		align-items: center;
		gap: 8px;
		flex: 0 0 auto;

		:global(.button) {
			height: 30px;
			padding: 0 var(--space-3);
			font-size: var(--text-xs);
		}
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

		&.no-scroll {
			overflow: hidden;
		}
	}

	.panel.divided-header {
		padding: 0;
		gap: 0;
	}

	.panel.divided-header .header {
		padding: 12px 16px;
		gap: 12px;
		border-bottom: 1px solid var(--border);
	}

	.panel.divided-header .title {
		font-size: var(--text-md);
		letter-spacing: -0.01em;
	}

	.panel.divided-header .close :global(svg) {
		width: 14px;
		height: 14px;
	}

	.panel.divided-header .body {
		padding: 14px 16px 16px;
		gap: 14px;
	}

	.panel.divided-header .body.nopadding {
		padding: 0;
		gap: 0;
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

		.panel.divided-header .header {
			padding: calc(10px + env(safe-area-inset-top)) 14px 10px;
		}

		.panel.divided-header .body {
			padding: 14px 16px calc(14px + env(safe-area-inset-bottom));
		}

		.panel.fixed-height {
			height: 50dvh;
			max-height: 50dvh;
			min-height: 0;
		}

		.panel.fullscreen {
			top: 0;
			bottom: 0;
			left: 0;
			width: 100%;
			max-height: none;
			height: 100dvh;
			border-radius: 0;
			z-index: var(--z-dialog-fullscreen);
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

	.panel-backdrop {
		display: contents;
	}

	.modal-backdrop {
		position: fixed;
		inset: 0;
		z-index: var(--z-dialog);
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 24px;
		background: var(--color-scrim-backdrop);
		backdrop-filter: blur(2px);
		-webkit-backdrop-filter: blur(2px);
	}

	.panel.modal {
		position: relative;
		top: auto;
		left: auto;
		bottom: auto;
		width: min(var(--modal-width, 460px), 100%);
		max-height: min(640px, calc(100dvh - 48px));
		min-height: 0;
		background: var(--surface-solid);
		backdrop-filter: none;
		-webkit-backdrop-filter: none;
		border-radius: var(--radius-control);
		box-shadow: var(--shadow-lg);
	}

	.panel.modal.modal-fixed-height {
		height: min(var(--modal-height), calc(100dvh - 48px));
	}

	@media screen and (max-width: 767px) {
		.modal-backdrop {
			padding: 0;
			align-items: stretch;
		}

		.panel.modal,
		.panel.modal.modal-fixed-height {
			width: 100%;
			height: 100dvh;
			max-height: 100dvh;
			border-radius: 0;
		}
	}
</style>
