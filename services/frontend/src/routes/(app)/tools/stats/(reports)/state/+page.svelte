<script lang="ts">
	import { getContext, untrack } from 'svelte';
	import StateBreakdown from '$lib/components/stats/StateBreakdown.svelte';
	import StatsCard from '$lib/components/stats/StatsCard.svelte';
	import StatsMessage from '$lib/components/stats/StatsMessage.svelte';
	import { formatStatNumber } from '$lib/components/stats/format';
	import { locale } from '../../lang';
	import { STATS_CONTEXT_KEY, type StatsLayoutState } from '../../layout.svelte.ts';
	import { PageState } from './page.svelte';

	const pageState = new PageState();
	const layoutState = getContext<StatsLayoutState>(STATS_CONTEXT_KEY);

	$effect(() => {
		untrack(() => pageState.init());
	});

	const subtitle = $derived(
		layoutState.totalTrees !== null
			? locale.treesCount(formatStatNumber(layoutState.totalTrees))
			: ''
	);
</script>

<StatsCard title={locale.reportStates()} {subtitle}>
	{#if pageState.loading}
		<StatsMessage message={locale.loading()} loading />
	{:else if pageState.error}
		<StatsMessage message={locale.error(pageState.error.description)} error />
	{:else if pageState.stats.length > 0}
		<StateBreakdown stats={pageState.stats} />
	{:else}
		<StatsMessage message={locale.noData()} />
	{/if}
</StatsCard>
