<script lang="ts">
	import CameraIcon from '$lib/icons/CameraIcon.svelte';
	import GalleryIcon from '$lib/icons/GalleryIcon.svelte';
	import FileUploaderDisplay from '$lib/ui/file-uploader-display/FileUploaderDisplay.svelte';
	import { FileUploader } from './FileUploader.svelte.ts';

	const {
		label,
		onBusy,
		onChange,
		small,
		single
	}: {
		label?: string;
		onChange: (files: string[]) => void;
		onBusy: (busy: boolean) => void;
		small?: boolean;
		single?: boolean;
	} = $props();

	const componentState = new FileUploader();

	$effect(() => {
		onBusy(componentState.busy);
	});

	$effect(() => {
		onChange(componentState.uploads);
	});
</script>

{#if label}
	<div class="label">{label}</div>
{/if}

<div class="uploader" class:small={!!small}>
	<label title="Take Photo">
		<CameraIcon />

		<input
			type="file"
			accept="image/jpeg,image/png,image/heic,image/heif,image/webp"
			onchange={componentState.handleChange}
			capture="environment"
			multiple={!single}
		/>
	</label>

	<label class="gallery" title="Pick from Gallery">
		<GalleryIcon />

		<input
			type="file"
			accept="image/jpeg,image/png,image/heic,image/heif,image/webp"
			onchange={componentState.handleChange}
			multiple={!single}
		/>
	</label>

	<FileUploaderDisplay
		items={componentState.items.map((item) => ({
			src: URL.createObjectURL(item.file),
			busy: item.uploading,
			error: item.error
		}))}
		onRetry={componentState.handleRetry}
	/>

	<div class="filler"></div>
</div>

<style>
	.label {
		margin: 0 0 var(--space-sm) 0;
		opacity: 0.75;
	}

	.uploader {
		display: flex;
		flex-direction: row;
		gap: var(--space-sm);
		justify-content: normal;

		height: 100px;

		/* Testing mobile UI in Storybook */
		&.small {
			height: 50px;
		}
	}

	label {
		height: 100%;
		aspect-ratio: 1;

		margin: 0;
		padding: 0;

		background-color: var(--color-surface-3);
		color: var(--color-text);
		padding: var(--space-sm);
		cursor: pointer;
		border-radius: var(--radius-md);
		box-sizing: border-box;

		input {
			visibility: hidden;
			width: 0;
			height: 0;
		}
	}

	.filler {
		flex-shrink: 1;
		flex-grow: 1;
	}

	@media (max-width: 1023px) {
		.uploader {
			height: 50px;
		}
	}

	@media (min-width: 1024px) {
		.gallery {
			display: none;
		}
	}
</style>
