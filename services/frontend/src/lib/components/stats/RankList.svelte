<script lang="ts">
	import { barWidth, formatStatNumber, type RankItem } from './format';

	const {
		items,
		max,
		suffix
	}: {
		items: RankItem[];
		max: number;
		suffix: string;
	} = $props();
</script>

<ol class="stats-rank-list">
	{#each items as item, idx (item.key)}
		<li class="stats-rank-row">
			<span class="stats-rank-num">{idx + 1}</span>
			<a class="stats-rank-label" href={item.href} title={item.label}>{item.label}</a>
			<span class="stats-rank-value">{formatStatNumber(item.count)}{suffix}</span>
			<div class="stats-rank-track">
				<div class="stats-rank-fill" style:width={barWidth(item.count, max)}></div>
			</div>
		</li>
	{/each}
</ol>

<style>
	.stats-rank-list {
		display: flex;
		flex-direction: column;
		gap: 9px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.stats-rank-row {
		display: grid;
		grid-template-columns: 22px minmax(0, 1fr) auto;
		grid-template-rows: auto auto;
		align-items: center;
		column-gap: 8px;
		row-gap: 4px;
	}

	.stats-rank-num {
		grid-row: 1 / span 2;
		font-size: 11px;
		font-weight: 700;
		color: var(--text-muted);
		font-variant-numeric: tabular-nums;
		text-align: center;
	}

	.stats-rank-label {
		display: block;
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-primary);
		text-decoration: none;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.stats-rank-label:hover {
		color: var(--accent-text);
		text-decoration: underline;
	}

	.stats-rank-value {
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-secondary);
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.stats-rank-track {
		grid-column: 2 / span 2;
		height: 6px;
		border-radius: var(--radius-full);
		background: var(--surface-muted);
		overflow: hidden;
	}

	.stats-rank-fill {
		height: 100%;
		border-radius: var(--radius-full);
		background: var(--accent);
	}
</style>
