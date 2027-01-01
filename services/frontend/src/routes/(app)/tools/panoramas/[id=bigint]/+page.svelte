<script lang="ts">
	import { getContext } from 'svelte';
	import { page } from '$app/state';
	import VideoUploader from './VideoUploader.svelte';
	import TrackUploader from './TrackUploader.svelte';
	import PanoramaPreview from './PanoramaPreview.svelte';
	import PanoramaInfo from './PanoramaInfo.svelte';
	import { PANORAMA_CONTEXT_KEY, type PanoramaLayoutState } from './layout.svelte.ts';
	import { PageState } from './page.svelte.ts';

	const id = $derived(page.params.id as string);
	const state = getContext<PanoramaLayoutState>(PANORAMA_CONTEXT_KEY);
	const pageState = new PageState();
</script>

<article>
	{#if state.isLoading}
		<p class="state" aria-busy="true">Loading panorama…</p>
	{:else if state.panorama}
		<PanoramaInfo panorama={state.panorama} />

		{#if state.panorama.status === 'NEEDS_FILES'}
			{#if !state.panorama.gpx_path}
				<TrackUploader panoramaId={id} onUploadSuccess={() => state.reload(id)} />
			{/if}

			{#if !state.panorama.source_video_path}
				<VideoUploader panoramaId={id} onUploadSuccess={() => state.reload(id)} />
			{/if}
		{:else if state.panorama.status === 'NEEDS_PROCESSING' || state.panorama.status === 'NEEDS_PROCESSING_FINISH'}
			<p class="notice">
				We are now processing your dataset: extracting images, correcting their position, etc. When
				we finish, you will get an email.
			</p>
		{:else if state.panorama.status === 'SUCCESS'}
			<PanoramaPreview panoramaId={id} />
		{/if}

		{#if state.panorama.status === 'SUCCESS' || state.panorama.status === 'FAILURE'}
			<div class="actions">
				<button
					class="pano-btn"
					type="button"
					disabled={pageState.isExporting}
					onclick={() => pageState.exportData(id)}
					>{pageState.isExporting ? 'Downloading…' : 'Download data'}</button
				>
			</div>
		{/if}
	{/if}
</article>

<style>
	article {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.state,
	.notice {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-secondary);
	}

	.state {
		padding: 28px 0;
		text-align: center;
		color: var(--text-muted);
	}

	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.pano-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		height: 36px;
		padding: 0 14px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-size: var(--text-xs);
		font-weight: 600;
		white-space: nowrap;
		cursor: pointer;
		transition: background var(--duration-fast) var(--ease-standard);
	}

	.pano-btn:hover:not(:disabled) {
		background: var(--surface-hover);
	}

	.pano-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.pano-btn:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}
</style>
