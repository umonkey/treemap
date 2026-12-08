<script lang="ts">
	import GalleryIcon from '$lib/icons/GalleryIcon.svelte';
	import type { UploadTarget } from '$lib/db';
	import { hasPermission } from '$lib/stores/authStore';
	import { isTouchDevice } from '$lib/utils/device';
	import { GalleryUploader } from './GalleryUploader.svelte.ts';
	import { locale } from './photos.lang';

	const {
		treeId,
		targetType = 'tree',
		targetId = treeId ?? '',
		inline = false
	}: {
		treeId?: string;
		targetType?: UploadTarget;
		targetId?: string;
		inline?: boolean;
	} = $props();

	const state = new GalleryUploader();
</script>

{#if $hasPermission('photo:create') && isTouchDevice()}
	<label
		class="tile gallery"
		class:inline
		title={inline ? locale.addFromGallery() : locale.pickFromGallery()}
		aria-label={inline ? locale.addFromGallery() : locale.pickFromGallery()}
	>
		<GalleryIcon />
		{#if inline}
			<span>{locale.addFromGallery()}</span>
		{/if}

		<input
			type="file"
			accept="image/jpeg,image/png,image/heic,image/heif,image/webp"
			multiple
			onchange={(e) => state.handleChange(targetType, targetId, e)}
		/>
	</label>
{/if}

<style>
	.tile {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 50px;
		height: 50px;
		padding: 0;
		box-sizing: border-box;
		border-radius: 50%;
		overflow: hidden;
		background-color: var(--color-primary);
		color: var(--color-primary-fg);
		cursor: pointer;
		box-shadow: var(--shadow-md);
		transition: box-shadow 0.15s var(--ease-standard);

		&:hover {
			box-shadow: var(--shadow-lg);
		}

		:global(svg) {
			display: block;
			width: 26px;
			height: 26px;
		}
	}

	.tile.inline {
		width: auto;
		height: 34px;
		padding: var(--space-xs) var(--space-sm);
		gap: var(--space-xs);
		border-radius: var(--radius-md);
		background-color: var(--color-primary);
		color: var(--color-primary-fg);
		font-size: var(--text-xs);
		line-height: 1;
		white-space: nowrap;
		box-shadow: none;
		transition: none;
		flex-shrink: 0;
	}

	.tile.inline:hover {
		box-shadow: none;
	}

	.tile.inline :global(svg) {
		width: 18px;
		height: 18px;
		flex-shrink: 0;
	}

	input {
		position: absolute;
		visibility: hidden;
		width: 0;
		height: 0;
	}
</style>
