<script lang="ts">
	import type { IStateStats } from '$lib/types';
	import { formatState } from '$lib/utils/trees';
	import { formatStatNumber } from './format';

	const { stats }: { stats: IStateStats[] } = $props();

	const total = $derived(stats.reduce((sum, item) => sum + item.count, 0));
</script>

{#if total > 0}
	<div class="stats-state-bar">
		{#each stats as item (item.state)}
			<div
				class="stats-state-seg"
				data-state={item.state}
				style:width={`${((item.count / total) * 100).toFixed(2)}%`}
				title={`${formatState(item.state)}: ${formatStatNumber(item.count)}`}
			></div>
		{/each}
	</div>
{/if}

<div class="stats-state-table">
	{#each stats as item (item.state)}
		{@const pct = total > 0 ? ((item.count / total) * 100).toFixed(1) : '0.0'}
		<div class="stats-state-item">
			<span class="stats-state-name">
				<span class="stats-state-dot" data-state={item.state}></span>{formatState(item.state)}
			</span>
			<span class="stats-state-meta">
				{formatStatNumber(item.count)} ({pct}%)
			</span>
		</div>
	{/each}
</div>

<style>
	.stats-state-bar {
		display: flex;
		height: 14px;
		border-radius: var(--radius-control);
		overflow: hidden;
		background: var(--surface-muted);
		margin-bottom: 14px;
	}

	.stats-state-seg {
		height: 100%;
	}

	.stats-state-seg[data-state='alive'] {
		background: var(--status-healthy);
	}

	.stats-state-seg[data-state='dead'] {
		background: var(--status-hazard);
	}

	.stats-state-seg[data-state='replaced'] {
		background: var(--status-heritage);
	}

	.stats-state-seg[data-state='gone'] {
		background: var(--text-muted);
	}

	.stats-state-seg[data-state='error'] {
		background: var(--status-watch);
	}

	.stats-state-seg[data-state='stump'] {
		background: var(--border-strong);
	}

	.stats-state-table {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
		gap: 8px;
	}

	.stats-state-item {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 8px 10px;
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
		background: var(--bg-page);
		font-size: var(--text-xs);
	}

	.stats-state-name {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		font-weight: 600;
		text-transform: capitalize;
	}

	.stats-state-dot {
		width: 8px;
		height: 8px;
		border-radius: 50%;
		flex: 0 0 auto;
	}

	.stats-state-dot[data-state='alive'] {
		background: var(--status-healthy);
	}

	.stats-state-dot[data-state='dead'] {
		background: var(--status-hazard);
	}

	.stats-state-dot[data-state='replaced'] {
		background: var(--status-heritage);
	}

	.stats-state-dot[data-state='gone'] {
		background: var(--text-muted);
	}

	.stats-state-dot[data-state='error'] {
		background: var(--status-watch);
	}

	.stats-state-dot[data-state='stump'] {
		background: var(--border-strong);
	}

	.stats-state-meta {
		font-variant-numeric: tabular-nums;
		color: var(--text-secondary);
		white-space: nowrap;
	}
</style>
