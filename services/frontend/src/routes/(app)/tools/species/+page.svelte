<script lang="ts">
	import { getContext, untrack } from 'svelte';
	import { SPECIES_CONTEXT_KEY, type SpeciesLayoutState } from './layout.svelte.ts';
	import { PageState } from './page.svelte';

	const pageState = new PageState();
	const layoutState = getContext<SpeciesLayoutState | undefined>(SPECIES_CONTEXT_KEY);

	$effect(() => {
		untrack(() => pageState.reload());
	});

	$effect(() => {
		if (layoutState) {
			layoutState.count = pageState.loading ? null : pageState.filteredSpecies.length;
		}
	});
</script>

<div class="species-modal">
	<div class="species-toolbar">
		<input
			class="species-search"
			type="search"
			placeholder="Filter species by name, local name, or Wikidata ID…"
			aria-label="Filter species"
			autocomplete="off"
			bind:value={pageState.query}
		/>
		<a class="species-add" href="/tools/species/add">Add species</a>
	</div>

	<div class="species-table-wrap">
		{#if pageState.loading}
			<div class="species-state" aria-busy="true">Loading species…</div>
		{:else if pageState.error}
			<div class="species-state error" role="alert">
				Error loading species: {pageState.error.description}
			</div>
		{:else if pageState.filteredSpecies.length > 0}
			<table class="species-table">
				<thead>
					<tr>
						<th>Name</th>
						<th class="col-qty">Qty</th>
						<th class="col-wikidata">Wikidata</th>
					</tr>
				</thead>
				<tbody>
					{#each pageState.filteredSpecies as item (item.name)}
						<tr>
							<td>
								<a href="/tools/species/{encodeURIComponent(item.name)}">{item.name}</a>
								{#if item.local}
									<div class="local">{item.local}</div>
								{/if}
							</td>
							<td class="col-qty">{item.count}</td>
							<td class="col-wikidata">
								{#if item.wikidata_id}
									<a
										href={`https://www.wikidata.org/wiki/${encodeURIComponent(item.wikidata_id)}`}
										target="_blank"
										rel="noreferrer"
									>
										{item.wikidata_id}
									</a>
								{:else}
									—
								{/if}
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		{:else}
			<div class="species-empty">
				{pageState.query.trim() ? 'No matching species.' : 'No species found.'}
			</div>
		{/if}
	</div>
</div>

<style>
	.species-modal {
		display: flex;
		flex-direction: column;
		flex: 1 1 auto;
		min-height: 0;
	}

	.species-toolbar {
		flex: 0 0 auto;
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 10px 16px;
		border-bottom: 1px solid var(--border);
		background: var(--surface-muted);
	}

	.species-search {
		flex: 1 1 auto;
		min-width: 0;
		height: 34px;
		padding: 0 10px;
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-size: var(--text-xs);
		outline: none;
	}

	.species-search:focus {
		border-color: var(--accent);
		box-shadow: 0 0 0 2px var(--accent-soft);
	}

	.species-search::placeholder {
		color: var(--text-muted);
	}

	.species-add {
		flex: 0 0 auto;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		height: 34px;
		padding: 0 12px;
		border-radius: var(--radius-control);
		background: var(--accent);
		color: var(--text-inverse);
		font-size: var(--text-xs);
		font-weight: 600;
		text-decoration: none;
		white-space: nowrap;
		cursor: pointer;
		transition: background var(--duration-fast) var(--ease-standard);
	}

	.species-add:hover {
		background: var(--accent-hover);
	}

	.species-add:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.species-table-wrap {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		overflow-x: auto;
	}

	.species-table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--text-xs);
		line-height: 1.45;
	}

	.species-table thead th {
		position: sticky;
		top: 0;
		z-index: 1;
		background: var(--surface-solid);
		color: var(--text-muted);
		font-size: 11px;
		font-weight: 700;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		text-align: left;
		padding: 9px 16px;
		border-bottom: 1px solid var(--border-strong);
		white-space: nowrap;
	}

	.species-table tbody td {
		padding: 10px 16px;
		border-bottom: 1px solid var(--border);
		vertical-align: top;
		color: var(--text-primary);
	}

	.species-table tbody tr:hover {
		background: var(--surface-hover);
	}

	.species-table tbody tr:last-child td {
		border-bottom: 0;
	}

	.species-table a {
		color: inherit;
		text-decoration: none;
	}

	.species-table a:hover {
		color: var(--accent-text);
		text-decoration: underline;
	}

	.local {
		margin-top: 2px;
		color: var(--text-muted);
		font-size: 11px;
	}

	.species-table .col-qty {
		width: 100px;
		text-align: right;
		white-space: nowrap;
		font-variant-numeric: tabular-nums;
		color: var(--text-secondary);
	}

	.species-table .col-wikidata {
		width: 180px;
		white-space: nowrap;
		color: var(--text-secondary);
		font-variant-numeric: tabular-nums;
	}

	.species-state,
	.species-empty {
		padding: 28px 16px;
		text-align: center;
		color: var(--text-muted);
		font-size: var(--text-xs);
	}

	.species-state.error {
		color: var(--color-danger);
	}

	@media screen and (max-width: 767px) {
		.species-toolbar {
			padding: 10px 14px;
		}

		.species-table thead th,
		.species-table tbody td {
			padding-left: 14px;
			padding-right: 14px;
		}

		.species-table .col-wikidata {
			width: auto;
		}
	}
</style>
