<script lang="ts">
	import { page } from '$app/state';
	import WikiIcon from '$lib/icons/WikipediaIcon.svelte';
	import { routes } from '$lib/routes';
	import { untrack } from 'svelte';
	import { PageState } from './page.svelte';

	const pageState = new PageState();

	const name = $derived(decodeURIComponent(page.params.name as string));

	$effect(() => {
		if (name) {
			untrack(() => pageState.reload(name));
		}
	});

	const species = $derived(pageState.species);
</script>

<svelte:head>
	{#if species}
		<title>Species: {species.name}</title>
	{/if}
</svelte:head>

<div class="species-page">
	{#if pageState.loading}
		<div class="species-state" aria-busy="true">Loading species…</div>
	{:else if pageState.error}
		<div class="species-state error" role="alert">
			Error loading species: {pageState.error.description}
		</div>
	{:else if species}
		<div class="species-head">
			<h2>{species.name}</h2>
			<a class="species-btn" href={`/tools/species/${encodeURIComponent(species.name)}/edit`}
				>Edit</a
			>
		</div>

		<dl>
			<dt>Local Name</dt>
			<dd>{species.local || '—'}</dd>

			<dt>Keywords</dt>
			<dd>
				{#if species.keywords.length}
					<ul>
						{#each species.keywords as keyword}
							<li>{keyword}</li>
						{/each}
					</ul>
				{:else}
					—
				{/if}
			</dd>

			<dt>Wikidata</dt>
			<dd>
				{#if species.wikidata_id}
					<a
						href={`https://www.wikidata.org/wiki/${encodeURIComponent(species.wikidata_id)}`}
						target="_blank"
						rel="noreferrer"
					>
						<span class="wiki-icon"><WikiIcon /></span>
						{species.wikidata_id}
					</a>
				{:else}
					—
				{/if}
			</dd>

			<dt>Map</dt>
			<dd>
				<a href={routes.searchSpecies(species.name)}>Trees on the map</a>
			</dd>
		</dl>

		<div class="actions">
			<a class="species-btn" href="/tools/species">Back to list</a>
		</div>
	{/if}
</div>

<style>
	.species-page {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.species-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.species-head h2 {
		margin: 0;
		font-size: var(--text-lg);
		font-weight: 700;
		color: var(--text-primary);
	}

	dl {
		margin: 0;
		display: grid;
		grid-template-columns: max-content minmax(0, 1fr);
		gap: 10px 18px;
		font-size: var(--text-xs);
		line-height: 1.45;
	}

	dt {
		color: var(--text-muted);
		font-size: 11px;
		font-weight: 700;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		padding-top: 1px;
	}

	dd {
		margin: 0;
		color: var(--text-primary);
	}

	dd ul {
		margin: 0;
		padding-left: 16px;
	}

	dd a {
		color: var(--accent-text);
		font-weight: 600;
		text-decoration: none;
	}

	dd a:hover {
		text-decoration: underline;
	}

	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		padding-top: 4px;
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
		transition: background var(--duration-fast) var(--ease-standard);
	}

	.species-btn:hover {
		background: var(--surface-hover);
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

	.wiki-icon {
		display: inline-block;
		height: 16px;
		width: 16px;
		vertical-align: text-bottom;
		margin-right: 4px;

		:global(svg) {
			height: 16px;
			width: 16px;
		}
	}

	@media screen and (max-width: 767px) {
		.species-page {
			padding: 12px 14px calc(16px + env(safe-area-inset-bottom));
		}
	}
</style>
