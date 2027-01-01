<script lang="ts">
	import { untrack } from 'svelte';
	import StatsCard from '$lib/components/stats/StatsCard.svelte';
	import StatsMessage from '$lib/components/stats/StatsMessage.svelte';
	import TopTrees from '$lib/components/stats/TopTrees.svelte';
	import type { ITree } from '$lib/types';
	import { formatCentimeters } from '$lib/utils/trees';
	import { locale } from '../../lang';
	import { PageState } from './page.svelte';

	const pageState = new PageState();

	$effect(() => {
		untrack(() => pageState.init());
	});

	const formatValue = (tree: ITree): string => formatCentimeters(tree.diameter);
</script>

<StatsCard title={locale.reportDiameter()} subtitle={locale.diameterSub()}>
	{#if pageState.loading}
		<StatsMessage message={locale.loading()} loading />
	{:else if pageState.error}
		<StatsMessage message={locale.error(pageState.error.description)} error />
	{:else if pageState.trees.length > 0}
		<TopTrees trees={pageState.trees} {formatValue} />
	{:else}
		<StatsMessage message={locale.noData()} />
	{/if}
</StatsCard>
