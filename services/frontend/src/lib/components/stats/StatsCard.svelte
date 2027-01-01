<script lang="ts">
	import type { Snippet } from 'svelte';

	const {
		title,
		subtitle,
		children
	}: {
		title: string;
		subtitle?: string;
		children: Snippet;
	} = $props();
</script>

<section class="stats-card">
	<div class="stats-card-head">
		<h3 class="stats-card-title">{title}</h3>
		{#if subtitle}
			<span class="stats-card-sub">{subtitle}</span>
		{/if}
	</div>
	{@render children()}
</section>

<style>
	.stats-card {
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		padding: 14px;
	}

	.stats-card-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		margin-bottom: 12px;
	}

	.stats-card-title {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 700;
		color: var(--text-primary);
	}

	.stats-card-sub {
		font-size: 11px;
		color: var(--text-muted);
		font-variant-numeric: tabular-nums;
	}
</style>
