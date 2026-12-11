<script lang="ts">
	import { PageState } from './page.svelte.ts';
	import { page } from '$app/state';
	import { formatDateTime } from '$lib/utils/strings';
	import { authStore } from '$lib/stores/authStore.svelte';
	import PanoramaViewer from '$lib/components/panoramas/PanoramaViewer.svelte';
	import { mapBottomPadding } from '$lib/components/map/mapBottomPadding';

	const pageState = new PageState();

	const id = $derived(page.params.id as string);

	const capturedAt = $derived(
		pageState.image?.captured_at ? formatDateTime(pageState.image.captured_at) : ''
	);

	const canEdit = $derived(authStore.hasPermission('pano:edit'));

	$effect(() => {
		pageState.reload(id);
	});

	$effect(() => {
		return pageState.cleanup;
	});
</script>

<svelte:head>
	<title>360 Panorama</title>
</svelte:head>

<div class="preview" use:mapBottomPadding>
	<div class="content">
		{#if pageState.image}
			<PanoramaViewer
				image={pageState.image}
				angle={pageState.angle}
				{canEdit}
				onMove={pageState.handleMove}
				onClose={pageState.handleClose}
			/>
			{#if capturedAt}
				<div class="control timestamp">
					{capturedAt}
				</div>
			{/if}
		{/if}
	</div>
</div>

<style>
	.preview {
		z-index: 2;
		display: flex;
		flex-direction: column;
		gap: var(--space-sm);
		padding: 0;
		background-color: var(--color-surface-1);
		box-sizing: border-box;
		position: relative;
	}

	.timestamp {
		position: absolute;
		bottom: 0;
		left: 0;
		width: auto;
		height: auto;
		padding: var(--space-xs) var(--space-sm);
		font-size: var(--text-xs);
		z-index: 1;
		cursor: default;
		background-color: var(--color-scrim-strong);
		color: var(--color-primary-fg);
		border-radius: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		border: none;

		&:hover {
			background-color: var(--color-media-bg);
		}
	}

	.content {
		flex-grow: 1;
		min-height: 0;
		display: flex;
		flex-direction: column;
		position: relative;
	}

	/* Mobile styles */
	@media screen and (max-width: 1023px) {
		.preview {
			position: fixed;
			bottom: var(--bottom-nav-height);
			left: 0;
			right: 0;
			height: 300px;
			border-top-left-radius: var(--radius-lg);
			border-top-right-radius: var(--radius-lg);
			animation: slideUp 0.2s ease-out;
		}
	}

	/* Desktop styles */
	@media screen and (min-width: 1024px) {
		.preview {
			position: fixed;
			bottom: var(--space-sm);
			left: var(--space-sm);
			width: 400px;
			height: 300px;
			border: none;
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
