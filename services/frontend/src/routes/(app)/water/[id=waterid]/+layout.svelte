<script lang="ts">
	import { setContext } from 'svelte';
	import { page } from '$app/state';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import SpinnerIcon from '$lib/icons/SpinnerIcon.svelte';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { mapPoiStore } from '$lib/stores/mapPoi.svelte';
	import WaterTabs from './components/WaterTabs.svelte';
	import { activeWaterTab } from './components/WaterTabs.svelte.ts';
	import { WATER_CONTEXT_KEY, WaterLayoutState } from './layout.svelte.ts';

	const { children } = $props();

	const state = new WaterLayoutState();
	setContext(WATER_CONTEXT_KEY, state);

	const id = $derived(page.params.id as string);

	// The POI store appends this to water URLs so map clicks keep the open tab.
	const tabSuffix = $derived(
		activeWaterTab(page.url.pathname, id, authStore.hasPermission('photo:read'))?.suffix ?? ''
	);

	$effect(() => {
		mapPoiStore.waterTab = tabSuffix;
	});

	// Separate, dependency-free effect: runs cleanup only when the water sidebar
	// unmounts. Avoids a transient reset on every tab change.
	$effect(() => {
		return () => {
			mapPoiStore.waterTab = '';
		};
	});

	$effect(() => state.init());

	$effect(() => {
		if (id) state.reload(id);
	});

	const isDialog = $derived(page.url.pathname === routes.waterEdit(id));

	const title = $derived(`${locale.waterTitle()} — ${locale.appTitle()}`);
</script>

<svelte:head>
	<title>{title}</title>
</svelte:head>

{#snippet header()}
	{#if state.source}
		<span class={isDialog ? 'dialog-title' : 'name'}
			>{isDialog ? locale.editWaterTitle() : locale.waterTitle()}</span
		>
	{:else if state.error || (state.statusCode !== undefined && state.statusCode !== 200)}
		<span class="name"
			>{state.statusCode === 404
				? locale.waterNotFound()
				: (state.error?.description ?? locale.waterNotFound())}</span
		>
	{/if}
{/snippet}

<MapPanel
	onClose={() => state.handleClose(page.url.pathname)}
	nopadding={!isDialog}
	fixedHeight
	modal={isDialog}
	modalWidth={460}
	dividedHeader={isDialog}
	{header}
>
	{#if isDialog}
		{#if state.source}
			{@render children()}
		{:else if state.loading}
			<div class="loading-state"><SpinnerIcon /></div>
		{/if}
	{:else}
		<div class="water-body">
			{#if state.source}
				{@const source = state.source}

				<div class="tabs">
					<WaterTabs {source} />
				</div>

				<div class="content padded">
					{@render children()}
				</div>
			{:else if state.loading}
				<div class="loading-state"><SpinnerIcon /></div>
			{/if}
		</div>
	{/if}
</MapPanel>

<style>
	.water-body {
		display: flex;
		flex-direction: column;
		gap: 12px;
		flex: 1;
		min-height: 0;
	}

	.padded {
		padding: 0;
	}

	.content {
		display: flex;
		flex-direction: column;
		gap: 12px;
		min-height: 0;
		scrollbar-width: none;
	}

	.loading-state {
		display: flex;
		align-items: center;
		justify-content: center;
		height: 100%;
		min-height: 100px;

		:global(svg) {
			width: 20px;
			height: 20px;
		}
	}

	.name {
		min-width: 0;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.dialog-title {
		min-width: 0;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	/**
	 * This is for desktops.
	 */
	@media (min-width: 1024px) {
		.content {
			overflow-y: auto;
		}
	}

	/**
	 * On mobile, the panel has a fixed height so switching tabs does not jump
	 * the layout; overflowing tab content scrolls internally.
	 **/
	@media screen and (max-width: 1023px) {
		.content {
			flex: 1 1 auto;
			min-height: 0;
			overflow-y: auto;
		}
	}
</style>
