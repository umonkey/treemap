<script lang="ts">
	import { locale as appLocale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import type { ITree } from '$lib/types';
	import { formatSpecies } from '$lib/utils/trees';

	const {
		trees,
		formatValue
	}: {
		trees: ITree[];
		formatValue: (tree: ITree) => string;
	} = $props();
</script>

<ol class="stats-top-list">
	{#each trees as tree, idx (tree.id)}
		<li class="stats-top-row">
			<span class="stats-top-rank">{idx + 1}</span>
			<a class="stats-top-main" href={routes.treeDetails(tree.id)}>
				<div class="stats-top-species">{formatSpecies(tree.species)}</div>
				<div class="stats-top-street">{tree.address || appLocale.addressUnknown()}</div>
			</a>
			<span class="stats-top-val">{formatValue(tree)}</span>
		</li>
	{/each}
</ol>

<style>
	.stats-top-list {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
	}

	.stats-top-row {
		display: grid;
		grid-template-columns: 24px minmax(0, 1fr) auto;
		align-items: center;
		gap: 10px;
		padding: 8px 0;
		border-bottom: 1px solid var(--border);
	}

	.stats-top-row:last-child {
		border-bottom: 0;
		padding-bottom: 0;
	}

	.stats-top-rank {
		font-size: 11px;
		font-weight: 700;
		color: var(--text-muted);
		font-variant-numeric: tabular-nums;
		text-align: center;
	}

	.stats-top-main {
		display: block;
		min-width: 0;
		color: inherit;
		text-decoration: none;
	}

	.stats-top-main:hover .stats-top-species {
		color: var(--accent-text);
		text-decoration: underline;
	}

	.stats-top-species {
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-primary);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.stats-top-street {
		font-size: 11px;
		color: var(--text-muted);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.stats-top-val {
		font-size: var(--text-xs);
		font-weight: 700;
		color: var(--accent-text);
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}
</style>
