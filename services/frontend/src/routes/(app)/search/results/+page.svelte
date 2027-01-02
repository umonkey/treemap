<script lang="ts">
	import { untrack } from 'svelte';
	import { page } from '$app/state';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import RightButton from '$lib/icons/RightButton.svelte';
	import SpinnerIcon from '$lib/icons/SpinnerIcon.svelte';
	import { routes } from '$lib/routes';
	import { mapLayerStore } from '$lib/stores/mapLayerStore.svelte';
	import Button from '$lib/ui/button/Button.svelte';
	import { formatSpecies, formatState, shortDetails } from '$lib/utils/trees';
	import { locale } from './lang';
	import { PageState } from './page.svelte';

	const pageState = new PageState();

	const query = $derived(page.url.searchParams.get('query') ?? '');

	$effect(() => {
		return pageState.init();
	});

	$effect(() => {
		const q = query;
		void mapLayerStore.missingQuery;
		untrack(() => {
			void pageState.reload(q);
		});
	});
</script>

<svelte:head>
	<title>{locale.tabTitle(query)}</title>
</svelte:head>

{#snippet header()}
	<h2 class="results-title">
		{#if pageState.query && (pageState.trees.length > 0 || !pageState.loading)}
			{locale.titleWithCount(pageState.trees.length)}
		{:else}
			{locale.title()}
		{/if}
	</h2>
{/snippet}

{#snippet actions()}
	{#if pageState.trees.length > 0}
		<Button type="button" nowrap onClick={() => pageState.download()}>
			{locale.download()}
		</Button>
	{/if}
{/snippet}

<MapPanel onClose={pageState.handleClose} dividedHeader nopadding {header} {actions}>
	{#if pageState.loading && pageState.trees.length === 0}
		<div class="panel-state" aria-busy="true">
			<SpinnerIcon />
			<span>{locale.loading()}</span>
		</div>
	{:else if !pageState.query}
		<div class="panel-state">{locale.emptyQuery()}</div>
	{:else if pageState.trees.length === 0}
		<div class="panel-state">{locale.noResults()}</div>
	{:else}
		<ul class="results-list">
			{#each pageState.trees as tree (tree.id)}
				{@const isSelected = pageState.selectedTreeId === tree.id}
				<li class="result-item" class:selected={isSelected}>
					<span class="result-dot" data-state={tree.state} aria-hidden="true"></span>
					<button
						type="button"
						class="result-select"
						aria-pressed={isSelected}
						onclick={() => pageState.selectTree(tree)}
					>
						<span class="result-primary">
							<span class="result-species">{formatSpecies(tree.species)}</span>
							<span class="result-state">{formatState(tree.state)}</span>
						</span>
						<span class="result-secondary">{shortDetails(tree)}</span>
					</button>
					<a
						class="result-preview"
						href={routes.treeDetails(tree.id)}
						aria-label={locale.preview()}
						title={locale.preview()}
					>
						<RightButton />
					</a>
				</li>
			{/each}
		</ul>
	{/if}
</MapPanel>

<style>
	.results-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.panel-state {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: var(--space-sm);
		min-height: 72px;
		padding: var(--space-4) var(--space-4);
		color: var(--text-muted);
		font-size: var(--text-sm);
		text-align: center;

		:global(svg) {
			width: 20px;
			height: 20px;
		}
	}

	.results-list {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
	}

	.result-item {
		display: grid;
		grid-template-columns: 8px minmax(0, 1fr) auto;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-3) var(--space-4);
		border-bottom: 1px solid var(--border);
		transition: background var(--duration-fast) var(--ease-standard);

		&:last-child {
			border-bottom: 0;
		}

		&:hover {
			background: var(--surface-hover);
		}

		&.selected {
			background: var(--accent-soft);
		}
	}

	.result-dot {
		width: 8px;
		height: 8px;
		border-radius: 50%;
		background: var(--status-healthy);

		&[data-state='alive'] {
			background: var(--status-healthy);
		}

		&[data-state='error'] {
			background: var(--status-watch);
		}

		&[data-state='dead'] {
			background: var(--status-hazard);
		}

		&[data-state='stump'] {
			background: var(--border-strong);
		}

		&[data-state='replaced'] {
			background: var(--status-heritage);
		}

		&[data-state='gone'] {
			background: var(--text-muted);
		}
	}

	.result-select {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 3px;
		min-width: 0;
		padding: 0;
		border: 0;
		background: transparent;
		color: inherit;
		font: inherit;
		text-align: left;
		cursor: pointer;

		&:focus-visible {
			outline: 2px solid var(--accent);
			outline-offset: 2px;
			border-radius: var(--radius-sm);
		}
	}

	.result-primary {
		display: flex;
		align-items: baseline;
		gap: var(--space-2);
		max-width: 100%;
		min-width: 0;
	}

	.result-species {
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text-primary);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.result-state {
		flex: 0 0 auto;
		font-size: var(--text-2xs);
		font-weight: 700;
		color: var(--text-muted);
	}

	.result-secondary {
		max-width: 100%;
		font-size: var(--text-xs);
		color: var(--text-secondary);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.result-preview {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		flex: 0 0 auto;
		width: 28px;
		height: 28px;
		border-radius: var(--radius-control);
		color: var(--text-muted);
		text-decoration: none;
		transition:
			background var(--duration-fast) var(--ease-standard),
			color var(--duration-fast) var(--ease-standard);

		:global(svg) {
			width: 20px;
			height: 20px;
		}

		&:hover {
			background: var(--surface-hover);
			color: var(--text-primary);
		}

		&:focus-visible {
			outline: 2px solid var(--accent);
		}
	}

	@media screen and (max-width: 1023px) {
		.result-item {
			padding: var(--space-3) var(--space-4);
		}
	}
</style>
