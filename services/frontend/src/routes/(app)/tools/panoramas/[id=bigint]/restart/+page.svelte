<script lang="ts">
	import { getContext } from 'svelte';
	import { page } from '$app/state';
	import Form from '$lib/ui/form/Form.svelte';
	import CheckInput from '$lib/ui/check-input/CheckInput.svelte';
	import { PANORAMA_CONTEXT_KEY, type PanoramaLayoutState } from '../layout.svelte.ts';
	import { PageState } from './page.svelte.ts';

	const id = $derived(page.params.id as string);
	const layout = getContext<PanoramaLayoutState>(PANORAMA_CONTEXT_KEY);
	const pageState = new PageState();
</script>

<article>
	{#if pageState.error}
		<p class="error">Error: {pageState.error.description}</p>
	{/if}

	{#if layout.panorama}
		<Form onSubmit={() => pageState.submit(id, layout)}>
			<CheckInput
				label="Delete temporary files (uncheck to preserve extracted files and retry with different settings)"
				bind:value={pageState.deleteTemporaryFiles}
			/>
			<CheckInput
				label="I understand that this process will incur additional cost"
				bind:value={pageState.understandCost}
			/>

			<div class="actions">
				<button
					class="pano-btn danger"
					type="button"
					disabled={!pageState.understandCost || pageState.isSaving}
					onclick={() => pageState.submit(id, layout)}>Restart Panorama</button
				>
				<a class="pano-btn" href={`/tools/panoramas/${id}`}>Cancel</a>
			</div>
		</Form>
	{/if}
</article>

<style>
	.error {
		color: var(--color-danger);
		font-size: var(--text-xs);
		margin: 0;
	}

	article {
		display: flex;
		flex-direction: column;
		gap: 14px;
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
		text-decoration: none;
		white-space: nowrap;
		cursor: pointer;
		transition:
			background var(--duration-fast) var(--ease-standard),
			border-color var(--duration-fast) var(--ease-standard);
	}

	.pano-btn:hover:not(:disabled) {
		background: var(--surface-hover);
	}

	.pano-btn.danger {
		border-color: transparent;
		background: var(--color-danger);
		color: var(--color-danger-fg);
	}

	.pano-btn.danger:hover:not(:disabled) {
		background: var(--color-danger-hover);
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
