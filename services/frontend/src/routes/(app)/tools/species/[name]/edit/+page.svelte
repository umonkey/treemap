<script lang="ts">
	import { page } from '$app/state';
	import Form from '$lib/ui/form/Form.svelte';
	import TextInput from '$lib/ui/text-input/TextInput.svelte';
	import { PageState } from './page.svelte';

	const pageState = new PageState();

	const name = $derived(decodeURIComponent(page.params.name as string));

	$effect(() => {
		if (name) {
			pageState.reload(name);
		}
	});
</script>

<svelte:head>
	{#if pageState.name}
		<title>Species Editor: {pageState.name}</title>
	{/if}
</svelte:head>

<div class="species-page">
	{#if pageState.loading}
		<div class="species-state" aria-busy="true">Loading species…</div>
	{:else if pageState.error}
		<div class="species-state error" role="alert">
			Error loading species: {pageState.error.description}
		</div>
	{:else}
		<Form onSubmit={pageState.handleSave}>
			<TextInput label="Name" value={pageState.name} onChange={() => {}} disabled />

			<TextInput
				label="Local Name"
				value={pageState.local}
				onChange={(value) => (pageState.local = value)}
			/>

			<TextInput
				label="Keywords"
				value={pageState.keywords}
				hint="Separate keywords with semicolons or commas."
				onChange={(value) => (pageState.keywords = value)}
			/>

			<TextInput
				label="Wikidata ID"
				value={pageState.wikidataId}
				placeholder="Q165145"
				hint="Wikidata item id, for example Q165145. Leave empty if unknown."
				onChange={(value) => (pageState.wikidataId = value)}
			/>

			<div class="actions">
				<button class="species-btn primary" type="submit" disabled={pageState.saving}>
					{pageState.saving ? 'Saving...' : 'Save'}
				</button>
				<a class="species-btn" href={`/tools/species/${encodeURIComponent(pageState.name)}`}
					>Cancel</a
				>
			</div>
		</Form>
	{/if}
</div>

<style>
	.species-page {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 16px;
	}

	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.species-btn {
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

	.species-btn:hover:not(:disabled) {
		background: var(--surface-hover);
	}

	.species-btn.primary {
		border-color: transparent;
		background: var(--accent);
		color: var(--text-inverse);
	}

	.species-btn.primary:hover:not(:disabled) {
		background: var(--accent-hover);
	}

	.species-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.species-btn:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.species-state {
		padding: 28px 0;
		text-align: center;
		color: var(--text-muted);
		font-size: var(--text-xs);
	}

	.species-state.error {
		color: var(--color-danger);
	}

	@media screen and (max-width: 767px) {
		.species-page {
			padding: 12px 14px calc(16px + env(safe-area-inset-bottom));
		}
	}
</style>
