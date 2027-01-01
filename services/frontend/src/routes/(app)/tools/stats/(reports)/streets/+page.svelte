<script lang="ts">
	import { untrack } from 'svelte';
	import RankList from '$lib/components/stats/RankList.svelte';
	import StatsCard from '$lib/components/stats/StatsCard.svelte';
	import StatsMessage from '$lib/components/stats/StatsMessage.svelte';
	import type { RankItem } from '$lib/components/stats/format';
	import { routes } from '$lib/routes';
	import { locale } from '../../lang';
	import { PageState } from './page.svelte';

	const pageState = new PageState();

	$effect(() => {
		untrack(() => pageState.init());
	});

	const items = $derived<RankItem[]>(
		pageState.stats.map((item) => ({
			key: item.address,
			label: item.address,
			count: item.count,
			href: routes.searchAddress(item.address)
		}))
	);

	const max = $derived(Math.max(...pageState.stats.map((item) => item.count), 1));
</script>

<StatsCard title={locale.reportStreets()} subtitle={locale.streetsSub()}>
	{#if pageState.loading}
		<StatsMessage message={locale.loading()} loading />
	{:else if pageState.error}
		<StatsMessage message={locale.error(pageState.error.description)} error />
	{:else if items.length > 0}
		<RankList {items} {max} suffix="" />
	{:else}
		<StatsMessage message={locale.noData()} />
	{/if}
</StatsCard>
