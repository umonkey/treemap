<script lang="ts">
	import { TrackUploaderState } from './TrackUploader.svelte.ts';
	import Button from '$lib/ui/button/Button.svelte';
	import Buttons from '$lib/ui/buttons/Buttons.svelte';

	const {
		panoramaId,
		onUploadSuccess
	}: {
		panoramaId: string;
		onUploadSuccess: () => void;
	} = $props();

	const componentState = new TrackUploaderState();

	let fileInput = $state<HTMLInputElement>();
	let selectedFile = $state<File | undefined>();

	const handleUploadClick = () => {
		fileInput?.click();
	};

	const handleFileChange = async (event: Event) => {
		const target = event.target as HTMLInputElement;
		const file = target.files?.[0];
		if (file) {
			selectedFile = file;
			await componentState.uploadTrack(panoramaId, file, onUploadSuccess);
		}
	};

	const handleRetry = async () => {
		if (selectedFile) {
			await componentState.uploadTrack(panoramaId, selectedFile, onUploadSuccess);
		}
	};

	const handleStartOver = () => {
		selectedFile = undefined;
		componentState.reset();
	};
</script>

<section>
	<h3>GPS track</h3>
	<p>The GPS track file is missing and needs to be uploaded.</p>

	{#if componentState.error}
		<p class="error">{componentState.error.description}</p>
	{/if}

	{#if componentState.isUploading}
		<div class="upload-progress">
			<div class="upload-status">
				<span>Uploading GPS track...</span>
			</div>
			<progress></progress>
		</div>
	{:else if componentState.error}
		<Buttons>
			<Button onClick={handleRetry}>Retry Upload</Button>
			<Button onClick={handleStartOver} type="secondary">Start Over</Button>
		</Buttons>
	{:else}
		<input
			type="file"
			accept=".gpx,application/gpx+xml"
			bind:this={fileInput}
			onchange={handleFileChange}
			style="display: none;"
		/>
		<Button onClick={handleUploadClick}>Upload GPS track</Button>
	{/if}
</section>

<style>
	section {
		margin-top: var(--space-sm);
		padding-top: var(--space-sm);
		border-top: 1px solid var(--color-sep);
	}

	.error {
		color: var(--color-danger);
	}

	.upload-progress {
		margin-top: var(--space-sm);
		width: 100%;
	}

	.upload-status {
		display: flex;
		justify-content: space-between;
		margin-bottom: var(--space-xs);
		font-size: var(--text-sm);
		color: var(--color-text-muted);
	}

	progress {
		display: block;
		width: 100%;
		height: 16px;
		border-radius: var(--radius-md);
		background-color: var(--color-progress-bg);
		border: none;
		appearance: none;
		-webkit-appearance: none;
	}

	progress::-webkit-progress-bar {
		background-color: var(--color-progress-bg);
		border-radius: var(--radius-md);
	}

	progress::-webkit-progress-value {
		background-color: var(--color-progress-fg);
		border-radius: var(--radius-md);
	}

	progress::-moz-progress-bar {
		background-color: var(--color-progress-fg);
		border-radius: var(--radius-md);
	}
</style>
