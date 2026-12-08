<script lang="ts">
	import { getContext } from 'svelte';
	import { page } from '$app/state';
	import { ALERT_CONTEXT_KEY, type AlertLayoutState } from '../layout.svelte.ts';
	import ChangeList from './ChangeList.svelte';
	import { locale } from './lang';
	import { PageState } from './page.svelte.ts';

	const pageState = new PageState();

	const layoutState = getContext<AlertLayoutState>(ALERT_CONTEXT_KEY);
	const alert = $derived(layoutState.alert);

	const id = $derived(page.params.id as string);

	$effect(() => {
		pageState.reload(id);
	});
</script>

{#if pageState.error}
	<p>{locale.errorLoading(pageState.error.description)}</p>
{:else if alert}
	<ChangeList changes={pageState.changes} />
{/if}
