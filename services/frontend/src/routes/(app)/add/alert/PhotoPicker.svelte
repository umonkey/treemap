<script lang="ts">
	import CameraIcon from '$lib/icons/CameraIcon.svelte';
	import GalleryIcon from '$lib/icons/GalleryIcon.svelte';
	import { isTouchDevice } from '$lib/utils/device';
	import { locale } from './lang';
	import { PhotoPickerLogic } from './PhotoPicker.svelte.ts';

	const { onFiles, disabled = false }: { onFiles: (files: File[]) => void; disabled?: boolean } =
		$props();

	const componentState = new PhotoPickerLogic();
</script>

<div class="picker">
	<label class="tile" class:disabled={!!disabled} title={locale.takePhoto()}>
		<CameraIcon />

		<input
			type="file"
			accept="image/jpeg,image/png,image/heic,image/heif,image/webp"
			capture="environment"
			multiple
			disabled={!!disabled}
			aria-label={locale.takePhoto()}
			onchange={(e) => componentState.handleChange(e, onFiles)}
		/>
	</label>

	{#if isTouchDevice()}
		<label class="tile gallery" class:disabled={!!disabled} title={locale.pickFromGallery()}>
			<GalleryIcon />

			<input
				type="file"
				accept="image/jpeg,image/png,image/heic,image/heif,image/webp"
				multiple
				disabled={!!disabled}
				aria-label={locale.pickFromGallery()}
				onchange={(e) => componentState.handleChange(e, onFiles)}
			/>
		</label>
	{/if}
</div>

<style>
	.picker {
		display: flex;
		flex-direction: row;
		gap: var(--space-sm);
	}

	.tile {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		height: var(--control-size);
		min-width: var(--control-size);
		margin: 0;
		padding: 0 var(--space-3);
		box-sizing: border-box;
		border: 1px solid transparent;
		border-radius: var(--radius-control);
		background-color: var(--accent);
		color: var(--text-inverse);
		cursor: pointer;

		&:hover:not(.disabled) {
			background-color: var(--accent-hover);
		}

		&:focus-within {
			outline: 2px solid var(--accent);
			outline-offset: 2px;
		}

		&.disabled {
			cursor: not-allowed;
			opacity: 0.5;
		}

		:global(svg) {
			display: block;
			width: 18px;
			height: 18px;
		}
	}

	input {
		position: absolute;
		width: 1px;
		height: 1px;
		margin: -1px;
		padding: 0;
		overflow: hidden;
		clip: rect(0 0 0 0);
		border: 0;
	}

	@media (min-width: 1024px) {
		.gallery {
			display: none;
		}
	}

	@media screen and (max-width: 767px) {
		.tile {
			height: 44px;
			min-width: 44px;
		}
	}
</style>
