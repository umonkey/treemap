<script lang="ts">
	import PageHeader from '$lib/ui/header/PageHeader.svelte';
	import NewTreesListItem from '$lib/components/tree/NewTreesListItem.svelte';
	import { PageState } from './page.svelte';

	const pageState = new PageState();

	$effect(() => {
		pageState.reload();
	});

	const format = (value: number | null): string => {
		if (!value) {
			return 'no data';
		}

		return `${(value * 100).toFixed(0)} cm`;
	};
</script>

<svelte:head>
	<title>Thickest Trees</title>
</svelte:head>

<article>
	<PageHeader text="Thickest Trees" />
	{#if pageState.loading}
		<p>Loading...</p>
	{:else if pageState.error}
		<p>{pageState.error.description}</p>
	{:else}
		{#each pageState.trees as tree (tree.id)}
			<NewTreesListItem id={tree.id} extra={format(tree.circumference)} />
		{/each}
	{/if}
</article>
