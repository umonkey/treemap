<script lang="ts">
	import { getContext } from 'svelte';
	import { page } from '$app/state';
	import { WATER_CONTEXT_KEY, type WaterLayoutState } from '../layout.svelte.ts';
	import ChangeList from './ChangeList.svelte';
	import { locale } from './lang';
	import { PageState } from './page.svelte.ts';

	const pageState = new PageState();

	const layoutState = getContext<WaterLayoutState>(WATER_CONTEXT_KEY);
	const source = $derived(layoutState.source);

	const id = $derived(page.params.id as string);

	$effect(() => {
		pageState.reload(id);
	});
</script>

{#if pageState.error}
	<p>{locale.errorLoading(pageState.error.description)}</p>
{:else if source}
	<ChangeList changes={pageState.changes} />
{/if}
