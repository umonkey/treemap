<script lang="ts">
	import SidebarSearchInput from '$lib/components/search/SidebarSearchInput.svelte';
	import CloseIcon from '$lib/icons/CloseIcon.svelte';
	import { locale } from '$lib/locale';
	import { isSidebarVisible } from '$lib/stores/mobileSidebarStore';
	import ToolGrid from './ToolGrid.svelte';
	import { ToolsSidebarLogic } from './ToolsSidebar.svelte.ts';

	const componentState = new ToolsSidebarLogic();
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<!-- svelte-ignore a11y_click_events_have_key_events -->
<div
	class="overlay"
	class:visible={!!$isSidebarVisible}
	onclick={componentState.handleOverlayClick}
>
	<div class="canvas">
		<div class="mobile-header">
			<button class="close-btn" onclick={componentState.close}>
				<CloseIcon />
			</button>
		</div>

		<div class="search">
			<SidebarSearchInput
				value={componentState.query}
				onInput={componentState.handleInput}
				onSearch={componentState.handleSearch}
				onClose={componentState.handleClose}
			/>
		</div>

		<h2>{locale.toolsHeading()}</h2>

		<ToolGrid onSelect={componentState.close} />
	</div>
</div>

<style>
	.canvas {
		height: 100dvh;
		width: var(--sidebar-width-desktop);
		position: fixed;
		top: 0;
		left: 0;
		box-sizing: border-box;

		background-color: var(--color-surface-1);

		display: flex;
		flex-direction: column;
		gap: var(--space-md);

		padding: var(--space-sm);
		padding-bottom: var(--space-md);
		border-right: 1px solid var(--color-sep);

		text-align: left;
		font-size: var(--text-md);

		color: var(--color-text);

		h2 {
			font-size: var(--text-lg);
			font-weight: 400;
			margin: 0;
			opacity: 0.5;
		}

		.mobile-header {
			display: none;
		}

		.search {
			display: none;
		}
	}

	/** Hide by default on small screens. **/
	@media screen and (max-width: 1023px) {
		.overlay {
			animation: fadeIn 0.2s ease-in-out;
			display: none;
			position: fixed;
			top: 0;
			left: 0;
			width: 100vw;
			height: 100dvh;
			background-color: var(--color-scrim);
			backdrop-filter: blur(2px);

			&.visible {
				display: block;
			}
		}

		.canvas {
			width: 100vw;
			height: auto;
			top: auto;
			bottom: 0;
			border-right: none;
			border-radius: var(--radius-lg) var(--radius-lg) 0 0;
			padding: var(--space-sm);
			padding-bottom: var(--space-md);
			animation: slideUp 0.2s ease-out;

			.mobile-header {
				position: absolute;
				top: var(--space-sm);
				right: var(--space-sm);
				z-index: 1;
				display: block;

				.close-btn {
					background-color: transparent;
					border: none;
					color: var(--color-text);
					width: 30px;
					height: 30px;
					padding: 0 var(--space-xs);
					cursor: pointer;
					opacity: 0.5;
				}
			}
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

	/** Must be below the preview on desktop, above on mobile. **/
	.overlay {
		z-index: var(--z-learn-result);
	}

	@media screen and (min-width: 1024px) {
		.canvas .search {
			display: block;
			padding: 0;
		}

		.overlay {
			z-index: 1;
		}
	}
</style>
