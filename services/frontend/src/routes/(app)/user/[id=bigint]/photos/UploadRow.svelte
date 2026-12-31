<script lang="ts">
	import type { IUpload } from '$lib/db';
	import { routes } from '$lib/routes';
	import DotsIcon from '$lib/icons/DotsIcon.svelte';

	const {
		upload,
		onMenu
	}: {
		upload: IUpload;
		onMenu: (upload: IUpload, event: MouseEvent) => void;
	} = $props();

	let objectUrl = $state<string>('');

	$effect(() => {
		const preview = upload.thumbnail ?? upload.image;

		if (!preview) {
			objectUrl = '';
			return;
		}

		const nextUrl = URL.createObjectURL(preview);
		objectUrl = nextUrl;

		return () => {
			URL.revokeObjectURL(nextUrl);
		};
	});

	const sizeLabel = $derived.by(() => {
		const bytes = upload.image?.size ?? upload.file_size;

		return bytes === undefined ? '' : `${(bytes / 1024 / 1024).toFixed(2)} MB`;
	});

	const targetHref = $derived.by(() => {
		switch (upload.target_type) {
			case 'water':
				return routes.waterPhotos(upload.target_id);
			case 'alert':
				return routes.alertPhotos(upload.target_id);
			default:
				return routes.treePhotos(upload.target_id);
		}
	});
</script>

<div class="upload-item">
	<a href={targetHref} class="link">
		{#if objectUrl}
			<img src={objectUrl} alt="Thumbnail" class="thumbnail" />
		{/if}
		{#if upload.status === 'uploading' && upload.progress !== undefined}
			<div class="progress-container">
				<div class="progress-bar" style="width: {upload.progress}%"></div>
			</div>
		{/if}
		<div class="overlay">
			{#if sizeLabel}
				{sizeLabel} - {upload.status}
			{:else}
				{upload.status}
			{/if}
		</div>
	</a>

	<button class="menu-trigger" onclick={(event) => onMenu(upload, event)} type="button">
		<DotsIcon />
	</button>
</div>

<style>
	.progress-container {
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 6px;
		background: var(--color-progress-bg);
		z-index: 1;
	}

	.progress-bar {
		height: 100%;
		background: var(--color-progress-fg);
		transition: width 0.3s var(--ease-standard);
	}

	.upload-item {
		position: relative;
		aspect-ratio: 1 / 1;
		width: 100%;
		overflow: hidden;
		border-radius: var(--radius-sm);
		border: 1px solid var(--color-border);
	}

	.link {
		display: block;
		width: 100%;
		height: 100%;
		text-decoration: none;
	}

	.thumbnail {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}

	.overlay {
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		background: var(--color-scrim);
		color: var(--color-primary-fg);
		padding: var(--space-xs) var(--space-sm);
		font-size: var(--text-xs);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
		text-transform: capitalize;
	}

	.menu-trigger {
		position: absolute;
		top: 0;
		right: 0;
		width: 30px;
		height: 30px;
		background: var(--color-scrim-strong);
		border: none;
		border-radius: 0 0 0 var(--radius-md);
		color: var(--color-primary-fg);
		cursor: pointer;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 0;
		z-index: 2;

		:global(svg) {
			width: 16px;
			height: 16px;
		}

		&:hover {
			background: var(--color-scrim);
		}
	}
</style>
