<script lang="ts">
	import { getContext } from 'svelte';
	import { page } from '$app/state';
	import TextInput from '$lib/ui/text-input/TextInput.svelte';
	import NumberInput from '$lib/ui/number-input/NumberInput.svelte';
	import Form from '$lib/ui/form/Form.svelte';
	import { roundOffset } from '$lib/utils/geo';
	import PanoramaAligner from './PanoramaAligner.svelte';
	import { PANORAMA_CONTEXT_KEY, type PanoramaLayoutState } from '../layout.svelte.ts';
	import { PageState } from './page.svelte.ts';

	const id = $derived(page.params.id as string);
	const layout = getContext<PanoramaLayoutState>(PANORAMA_CONTEXT_KEY);
	const pageState = new PageState();

	$effect(() => {
		pageState.init(layout.panorama);
	});
</script>

<article>
	{#if pageState.error}
		<p class="error">Error: {pageState.error.description}</p>
	{/if}

	{#if pageState.draft}
		{@const draft = pageState.draft}

		<Form onSubmit={() => pageState.save(layout)}>
			<TextInput label="Title" value={draft.title} onChange={(v) => (draft.title = v)} />

			<PanoramaAligner
				panoramaId={id}
				bind:latOffset={draft.lat_offset}
				bind:lonOffset={draft.lon_offset}
			/>

			<NumberInput
				label="Latitude Offset"
				value={draft.lat_offset}
				step={0.0000001}
				min={Number.NEGATIVE_INFINITY}
				onChange={(v) => (draft.lat_offset = roundOffset(v))}
			/>

			<NumberInput
				label="Longitude Offset"
				value={draft.lon_offset}
				step={0.0000001}
				min={Number.NEGATIVE_INFINITY}
				onChange={(v) => (draft.lon_offset = roundOffset(v))}
			/>

			<div class="actions">
				<button class="pano-btn primary" type="submit" disabled={pageState.isSaving}>
					Save Changes
				</button>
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

	.pano-btn.primary {
		border-color: transparent;
		background: var(--accent);
		color: var(--text-inverse);
	}

	.pano-btn.primary:hover:not(:disabled) {
		background: var(--accent-hover);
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
