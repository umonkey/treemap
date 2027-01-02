<script lang="ts">
	import SpinnerIcon from '$lib/icons/SpinnerIcon.svelte';
	import UploadIcon from '$lib/icons/UploadIcon.svelte';
	import type { UploadTarget } from '$lib/db';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { authStore } from '$lib/stores/authStore.svelte';
	import Buttons from '$lib/ui/buttons/Buttons.svelte';
	import CameraUploader from './CameraUploader.svelte';
	import { Gallery } from './Gallery.svelte.ts';
	import GalleryUploader from './GalleryUploader.svelte';
	import ImageViewer from './ImageViewer.svelte';
	import { locale as photosLocale } from './photos.lang';

	const {
		id,
		count,
		species,
		targetType = 'tree',
		canUpload,
		fullwidth = false
	}: {
		id: string;
		count?: number | undefined;
		species?: string | undefined;
		targetType?: UploadTarget;
		canUpload?: boolean | undefined;
		fullwidth?: boolean;
	} = $props();

	const gallery = new Gallery();

	// The files are fetched here, but the caller usually already knows how many
	// photos to expect: reserve that many tiles while loading so the grid does
	// not jump once the images arrive.
	const placeholders = $derived(gallery.loading ? (count ?? 0) : 0);

	// No photos to show once loading settled, nothing is queued and no error is up.
	const isEmpty = $derived(
		!gallery.error && !gallery.loading && gallery.slides.length === 0 && gallery.queue.length === 0
	);

	$effect(() => {
		gallery.configure(targetType, canUpload);
		gallery.reload(id, species ?? '');
	});

	$effect(() => {
		return gallery.watchQueue(id, targetType);
	});

	$effect(() => {
		return gallery.watchUploads(id, targetType);
	});

	$effect(() => gallery.watchHash());

	const handleLoad = (e: Event) => {
		const target = e.currentTarget as HTMLImageElement;
		target.style.opacity = '1';
	};
</script>

<div
	class="gallery"
	role="group"
	ondragover={gallery.handleDragOver}
	ondragenter={gallery.handleDragEnter}
	ondragleave={gallery.handleDragLeave}
	ondrop={(event) => gallery.handleDrop(id, event, targetType)}
>
	{#if gallery.error}
		<p>{gallery.error}</p>
	{/if}

	{#if canUpload ?? authStore.hasPermission('photo:create')}
		<div class="uploaders">
			<Buttons>
				<CameraUploader treeId={id} {targetType} targetId={id} inline />
				<GalleryUploader treeId={id} {targetType} targetId={id} inline />
				{#if gallery.queue.length > 0}
					<button
						type="button"
						class="upload-btn"
						onclick={gallery.startUpload}
						title={photosLocale.upload()}
						aria-label={photosLocale.upload()}
					>
						<UploadIcon />
						<span>{photosLocale.upload()}</span>
					</button>
				{/if}
			</Buttons>
		</div>
	{/if}

	{#if isEmpty}
		<p class="empty">{locale.noPhotos()}</p>
	{/if}

	<div class="grid" class:fullwidth>
		{#each gallery.queue as item (item.id)}
			<a
				class="tile queued"
				class:busy={item.busy}
				href={authStore.value?.user.id
					? routes.userPhotos(authStore.value.user.id)
					: routes.profile()}
				title="Uploading"
			>
				<img src={item.src} alt="Uploading" onload={handleLoad} />
				{#if item.busy}
					<div class="spinner"><SpinnerIcon /></div>
				{/if}
			</a>
		{/each}

		{#if !gallery.error}
			{#each gallery.slides as item (item.id)}
				<button
					type="button"
					class="tile"
					onclick={() => gallery.openViewer(item)}
					title={item.label}
				>
					<img src={item.small} loading="lazy" alt="Tree" onload={handleLoad} />
					{#if item.label}
						<span class="badge">{item.label}</span>
					{/if}
				</button>
			{:else}
				{#each Array(placeholders).keys() as index (index)}
					<div class="tile placeholder"></div>
				{/each}
			{/each}
		{/if}
	</div>

	{#if gallery.selected}
		<ImageViewer
			item={gallery.selected}
			slides={gallery.slides}
			onClose={gallery.closeViewer}
			onSelect={gallery.selectViewer}
		/>
	{/if}

	{#if gallery.dragging}
		<div class="drop-zone" aria-hidden="true">
			<span class="drop-icon"><UploadIcon /></span>
			<span>{locale.dropPhotos()}</span>
		</div>
	{/if}
</div>

<style>
	.gallery {
		position: relative;
		width: 100%;
	}

	.drop-zone {
		position: absolute;
		inset: 0;
		z-index: 1;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: var(--space-sm);
		box-sizing: border-box;
		padding: var(--space-md);
		text-align: center;
		border: 2px dashed var(--color-border-focus);
		border-radius: var(--radius-md);
		background-color: color-mix(in srgb, var(--color-surface-3) 90%, transparent);
		color: var(--color-text);
		font-weight: 600;
		pointer-events: none;

		.drop-icon {
			display: block;
			width: 32px;
			height: 32px;

			:global(svg) {
				width: 100%;
				height: 100%;
			}
		}
	}

	.empty {
		margin: 0;
	}

	.uploaders {
		margin-bottom: var(--space-sm);
	}

	.upload-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: auto;
		height: 34px;
		padding: var(--space-xs) var(--space-sm);
		gap: var(--space-xs);
		border: none;
		border-radius: var(--radius-md);
		background-color: var(--color-primary);
		color: var(--color-primary-fg);
		font: inherit;
		font-size: var(--text-xs);
		line-height: 1;
		white-space: nowrap;
		cursor: pointer;
		flex-shrink: 0;

		:global(svg) {
			display: block;
			width: 18px;
			height: 18px;
			flex-shrink: 0;
		}
	}

	.grid {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: var(--space-sm);

		&.fullwidth {
			gap: 1px;
			margin-inline: calc(-1 * var(--space-sm));
		}
	}

	.tile {
		position: relative;
		display: block;
		aspect-ratio: 1/1;
		overflow: hidden;
		background-color: var(--color-surface-2);
		border: none;
		padding: 0;
		font: inherit;
		cursor: pointer;

		&.queued {
			opacity: 0.5;
		}
	}

	.tile.queued .spinner {
		position: absolute;
		inset: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 25%;
		background-color: var(--color-scrim);
	}

	.tile img {
		display: block;
		width: 100%;
		height: 100%;
		object-fit: cover;
		color: transparent;
		background-color: var(--color-scrim-light);
		opacity: 0;
		transition: opacity 0.1s var(--ease-standard);
	}

	.tile.placeholder {
		background-color: var(--color-scrim-light);
	}

	.tile .badge {
		position: absolute;
		left: 6px;
		bottom: 6px;
		padding: var(--space-2xs) var(--space-2);
		border-radius: var(--radius-full);
		background-color: var(--surface-solid);
		color: var(--text-primary);
		font-size: var(--text-2xs);
		font-weight: 700;
		line-height: 1.2;
		letter-spacing: 0.02em;
		box-shadow: var(--shadow-sm);
	}
</style>
