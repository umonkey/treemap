<script lang="ts">
	import type { PanoramaImage } from '$lib/api/panoramas';
	import { componentState } from './PanoramaViewer.svelte.ts';
	import { untrack } from 'svelte';
	import 'pannellum/build/pannellum.css';
	import CloseIcon from '$lib/icons/CloseIcon.svelte';
	import PlusIcon from '$lib/icons/PlusIcon.svelte';
	import TrashIcon from '$lib/icons/TrashIcon.svelte';
	import FullScreenIcon from '$lib/icons/FullScreenIcon.svelte';
	import ShowIcon from '$lib/icons/ShowIcon.svelte';
	import HideIcon from '$lib/icons/HideIcon.svelte';
	import CrossHair from '$lib/icons/CrossHair.svelte';

	interface Props {
		image: PanoramaImage;
		angle?: number;
		canEdit?: boolean;
		canHide?: boolean;
		canFullScreen?: boolean;
		onMove?: (angle: number) => void;
		onClose?: () => void;
	}

	const {
		image,
		angle = 0,
		canEdit = false,
		canHide = false,
		canFullScreen = true,
		onMove,
		onClose
	}: Props = $props();

	let container = $state<HTMLElement | null>(null);
	let fullscreenElement = $state<HTMLElement | null>(null);

	$effect(() => {
		if (container && image.url) {
			const initialYaw = untrack(() => angle);
			componentState.init(container, image, initialYaw, onMove);
		}
		return () => {
			componentState.destroy();
		};
	});

	$effect(() => {
		componentState.setHintsContext(image.id, canEdit);
	});

	$effect(() => {
		window.addEventListener('keydown', componentState.handleKeydown);
		return () => {
			window.removeEventListener('keydown', componentState.handleKeydown);
		};
	});

	$effect(() => {
		console.log('New angle:', componentState.yaw);
	});
</script>

<div class="panorama-viewer" bind:this={fullscreenElement}>
	<div class="viewer" bind:this={container}>
		{#if !image.url}
			<p>Loading image...</p>
		{/if}
	</div>

	<div class="header">
		<div class="top-left">
			{#if canFullScreen}
				<button
					type="button"
					class="control fullscreen"
					onclick={() => componentState.toggleFullscreen(fullscreenElement)}
					aria-label="Fullscreen"
				>
					<FullScreenIcon />
				</button>
			{/if}
		</div>
		{#if onClose}
			<div class="top-right">
				<button type="button" class="control close" onclick={onClose} aria-label="Close">
					<CloseIcon />
				</button>
			</div>
		{/if}
	</div>

	{#if canEdit || canHide}
		<div class="middle-right">
			{#if canEdit}
				<button
					type="button"
					class="control add"
					onclick={() => componentState.handleAddHint()}
					disabled={componentState.isBusy}
					aria-label="Add Tree"
				>
					<PlusIcon />
				</button>
				<button
					type="button"
					class="control delete"
					onclick={() => componentState.handleDeleteHints()}
					disabled={componentState.isBusy}
					aria-label="Delete Trees"
				>
					<TrashIcon />
				</button>
			{/if}
			{#if canHide}
				<button
					type="button"
					class="control visibility"
					onclick={() => componentState.handleToggleHidden()}
					disabled={componentState.isBusy}
					aria-label={componentState.isHidden ? 'Show image' : 'Hide image'}
					title={componentState.isHidden ? 'Show image' : 'Hide image'}
				>
					{#if componentState.isHidden}
						<ShowIcon />
					{:else}
						<HideIcon />
					{/if}
				</button>
			{/if}
		</div>
	{/if}

	<div class="crosshair">
		<CrossHair />
	</div>
</div>

<style>
	.panorama-viewer {
		position: relative;
		width: 100%;
		height: 100%;

		&:fullscreen {
			width: 100vw;
			height: 100vh;
			background-color: var(--color-media-bg);
		}
	}

	.header {
		position: absolute;
		top: 10px;
		left: 10px;
		right: 10px;
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		background-color: transparent;
		z-index: 1;
	}

	.middle-right {
		position: absolute;
		top: 50%;
		right: 10px;
		transform: translateY(-50%);
		display: flex;
		flex-direction: column;
		background-color: var(--color-surface-1);
		color: var(--color-text);
		border-radius: var(--radius-sm);
		overflow: hidden;
		box-shadow: var(--shadow-sm);
		z-index: 1;

		.control + .control {
			border-top: 1px solid var(--color-sep);
		}
	}

	.top-left,
	.top-right {
		display: flex;
		flex-direction: column;
		background-color: var(--color-surface-1);
		color: var(--color-text);
		border-radius: var(--radius-sm);
		overflow: hidden;
		box-shadow: var(--shadow-sm);
	}

	.control {
		width: 29px;
		height: 29px;
		cursor: pointer;
		background-color: transparent;
		border: none;
		color: inherit;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 0;

		&:hover {
			background-color: var(--color-surface-2);
		}

		&:disabled {
			opacity: 0.5;
			cursor: not-allowed;
		}

		:global(svg) {
			width: 20px;
			height: 20px;
		}
	}

	.crosshair {
		position: absolute;
		left: 50%;
		top: 50%;
		z-index: 10;
		transform: translate(-50%, -50%);
		width: 50px;
		height: 50px;
		pointer-events: none;
		color: var(--color-primary-fg);
		filter: drop-shadow(0 0 2px var(--color-scrim));

		:global(svg) {
			width: 100%;
			height: 100%;
			fill: currentColor;
		}

		:global(.cls-1) {
			fill: currentColor;
		}
	}

	.viewer {
		width: 100%;
		height: 100%;
		min-height: 200px;
		background-color: var(--color-media-bg);
		overflow: hidden;
	}

	:global(.pnlm-container) {
		background-color: var(--color-media-bg);
	}

	:global(.tree-marker) {
		width: 2px;
		height: 2000px;
		background-color: color-mix(in srgb, var(--green-5) 80%, transparent) !important;
		border: none !important;
		pointer-events: none;
		background-image: none !important;
	}

	:global(.pnlm-hotspot.tree-marker) {
		cursor: default;
	}

	:global(.pnlm-hotspot-base.tree-marker-disc) {
		width: 30px;
		height: 30px;
		border-radius: 50%;
		background-color: var(--green-5) !important;
		border: 2px solid var(--color-primary-fg) !important;
		background-image: none !important;
		box-sizing: border-box;
		display: flex;
		align-items: center;
		justify-content: center;
		cursor: pointer;
	}

	:global(.tree-marker-disc svg) {
		width: 16px;
		height: 16px;
		color: var(--gray-12);
	}

	:global(.pnlm-hotspot-base.image-marker-disc) {
		width: 30px;
		height: 30px;
		border-radius: 50%;
		background-color: var(--blue-4) !important;
		border: 2px solid var(--color-primary-fg) !important;
		background-image: none !important;
		box-sizing: border-box;
		display: flex;
		align-items: center;
		justify-content: center;
		cursor: pointer;
	}

	:global(.image-marker-disc svg) {
		width: 16px;
		height: 16px;
		color: var(--gray-12);
	}
</style>
