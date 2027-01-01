<script lang="ts">
	import { setContext } from 'svelte';
	import { page } from '$app/state';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
	import { SPECIES_CONTEXT_KEY, SpeciesLayoutState } from './layout.svelte.ts';

	const { children } = $props();

	const layoutState = new SpeciesLayoutState();
	setContext(SPECIES_CONTEXT_KEY, layoutState);

	const path = $derived(page.url.pathname);
	const title = $derived.by(() => {
		if (path === '/tools/species') return 'Species List';
		if (path === '/tools/species/add') return 'Add Species';
		if (path.endsWith('/edit')) return 'Species Editor';
		return 'Species';
	});
</script>

<svelte:head>
	<title>{title} — {appLocale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="species-title">{title}</h2>
	{#if layoutState.count !== null}
		<span class="species-count">{layoutState.count}</span>
	{/if}
{/snippet}

<MapPanel
	onClose={() => goto(routes.home())}
	modal
	modalWidth={920}
	modalHeight={680}
	dividedHeader
	nopadding
	noScroll
	{header}
>
	<AuthWrapper permission="species:manage">
		{@render children()}
	</AuthWrapper>
</MapPanel>

<style>
	.species-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.species-count {
		display: inline-flex;
		align-items: center;
		padding: 1px 7px;
		border-radius: var(--radius-full);
		background: var(--surface-muted);
		color: var(--text-secondary);
		font-size: 11px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}
</style>
