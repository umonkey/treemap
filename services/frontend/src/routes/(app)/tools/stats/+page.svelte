<script lang="ts">
	import { untrack } from 'svelte';
	import RankList from '$lib/components/stats/RankList.svelte';
	import StatsCard from '$lib/components/stats/StatsCard.svelte';
	import StatsMessage from '$lib/components/stats/StatsMessage.svelte';
	import {
		buildHeatmapCells,
		formatStatNumber,
		type HeatmapCell,
		type RankItem
	} from '$lib/components/stats/format';
	import { routes } from '$lib/routes';
	import { locale } from './lang';
	import { PageState } from './page.svelte';

	const pageState = new PageState();

	let heatmapScroll = $state<HTMLDivElement | null>(null);
	let hoveredCell = $state<HeatmapCell | undefined>(undefined);

	$effect(() => {
		untrack(() => pageState.init());
	});

	const heatmapCells = $derived(buildHeatmapCells(pageState.heatmap));
	const heatmapTotal = $derived(heatmapCells.reduce((sum, cell) => sum + cell.value, 0));
	const contributorsMax = $derived(
		Math.max(...pageState.contributors.map((item) => item.count), 1)
	);

	const contributorItems = $derived<RankItem[]>(
		pageState.contributors.map((item) => ({
			key: item.id,
			label: item.name,
			count: item.count,
			href: routes.userDetails(item.id)
		}))
	);

	$effect(() => {
		if (heatmapCells.length > 0 && heatmapScroll) {
			const el = heatmapScroll;

			requestAnimationFrame(() => {
				el.scrollLeft = el.scrollWidth;
			});
		}
	});
</script>

{#if pageState.loading}
	<StatsMessage message={locale.loading()} loading />
{:else if pageState.error}
	<StatsMessage message={locale.error(pageState.error.description)} error />
{:else}
	<StatsCard
		title={locale.globalActivity()}
		subtitle={locale.heatmapSubtitle(formatStatNumber(heatmapTotal))}
	>
		{#if heatmapCells.length > 0}
			<div class="stats-heatmap-scroll" bind:this={heatmapScroll}>
				<div class="stats-heatmap-grid" role="img" aria-label={locale.heatmapLabel()}>
					{#each heatmapCells as cell (cell.date)}
						<button
							type="button"
							class="stats-hm-cell"
							data-level={cell.level}
							aria-label={locale.dayUpdates(cell.date, formatStatNumber(cell.value))}
							title={locale.dayUpdates(cell.date, formatStatNumber(cell.value))}
							onmouseenter={() => (hoveredCell = cell)}
							onfocus={() => (hoveredCell = cell)}
							onclick={() => (hoveredCell = cell)}
						></button>
					{/each}
				</div>
			</div>
			<div class="stats-heatmap-foot">
				<span class="stats-heatmap-info">
					{hoveredCell
						? locale.dayUpdates(hoveredCell.date, formatStatNumber(hoveredCell.value))
						: locale.heatmapHint()}
				</span>
				<span class="stats-heatmap-legend" aria-hidden="true">
					<span>{locale.less()}</span>
					{#each [0, 1, 2, 3, 4] as level (level)}
						<span class="stats-legend-swatch" data-level={level}></span>
					{/each}
					<span>{locale.more()}</span>
				</span>
			</div>
		{:else}
			<StatsMessage message={locale.noActivity()} />
		{/if}
	</StatsCard>

	<StatsCard title={locale.contributorsTitle()} subtitle={locale.last30Days()}>
		{#if contributorItems.length > 0}
			<RankList items={contributorItems} max={contributorsMax} suffix={locale.updatesSuffix()} />
		{:else}
			<StatsMessage message={locale.noContributors()} />
		{/if}
	</StatsCard>
{/if}

<style>
	.stats-heatmap-scroll {
		overflow-x: auto;
		padding-bottom: 4px;
	}

	.stats-heatmap-grid {
		display: grid;
		grid-template-rows: repeat(7, 11px);
		grid-auto-flow: column;
		grid-auto-columns: 11px;
		gap: 3px;
		width: max-content;
	}

	.stats-hm-cell {
		width: 11px;
		height: 11px;
		border-radius: 2px;
		background: var(--surface-muted);
		border: 0;
		padding: 0;
		cursor: default;
	}

	.stats-hm-cell[data-level='1'] {
		background: color-mix(in srgb, var(--accent) 28%, var(--surface-muted));
	}

	.stats-hm-cell[data-level='2'] {
		background: color-mix(in srgb, var(--accent) 52%, var(--surface-muted));
	}

	.stats-hm-cell[data-level='3'] {
		background: color-mix(in srgb, var(--accent) 76%, var(--surface-muted));
	}

	.stats-hm-cell[data-level='4'] {
		background: var(--accent);
	}

	.stats-hm-cell:hover {
		outline: 1px solid var(--text-primary);
		outline-offset: 0;
	}

	.stats-heatmap-foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		margin-top: 8px;
		font-size: 11px;
		color: var(--text-muted);
	}

	.stats-heatmap-info {
		font-variant-numeric: tabular-nums;
		min-height: 15px;
	}

	.stats-heatmap-legend {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		flex: 0 0 auto;
	}

	.stats-legend-swatch {
		width: 10px;
		height: 10px;
		border-radius: 2px;
		background: var(--surface-muted);
	}

	.stats-legend-swatch[data-level='1'] {
		background: color-mix(in srgb, var(--accent) 28%, var(--surface-muted));
	}

	.stats-legend-swatch[data-level='2'] {
		background: color-mix(in srgb, var(--accent) 52%, var(--surface-muted));
	}

	.stats-legend-swatch[data-level='3'] {
		background: color-mix(in srgb, var(--accent) 76%, var(--surface-muted));
	}

	.stats-legend-swatch[data-level='4'] {
		background: var(--accent);
	}
</style>
