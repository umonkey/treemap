<script lang="ts">
	import { setContext } from 'svelte';
	import { page } from '$app/state';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import SpinnerIcon from '$lib/icons/SpinnerIcon.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { mapPoiStore } from '$lib/stores/mapPoi.svelte';
	import AlertTabs from './components/AlertTabs.svelte';
	import { activeAlertTab } from './components/AlertTabs.svelte.ts';
	import { locale } from './lang';
	import { ALERT_CONTEXT_KEY, AlertLayoutState } from './layout.svelte.ts';

	const { children } = $props();

	const state = new AlertLayoutState();
	setContext(ALERT_CONTEXT_KEY, state);

	const id = $derived(page.params.id as string);

	// The POI store appends this to alert URLs so map clicks keep the open tab.
	const tabSuffix = $derived(
		activeAlertTab(page.url.pathname, id, authStore.hasPermission('photo:read'))?.suffix ?? ''
	);

	$effect(() => {
		mapPoiStore.alertTab = tabSuffix;
	});

	// Separate, dependency-free effect: runs cleanup only when the alert sidebar
	// unmounts. Avoids a transient reset on every tab change.
	$effect(() => {
		return () => {
			mapPoiStore.alertTab = '';
		};
	});

	$effect(() => state.init());

	$effect(() => {
		if (id) state.reload(id);
	});

	const isDialog = $derived(page.url.pathname === routes.alertEdit(id));

	const title = $derived(`${locale.title()} — ${appLocale.appTitle()}`);
</script>

<svelte:head>
	<title>{title}</title>
</svelte:head>

{#snippet header()}
	{#if state.alert}
		<span class="name">{isDialog ? appLocale.editAlertTitle() : locale.title()}</span>
	{:else if state.error || (state.statusCode !== undefined && state.statusCode !== 200)}
		<span class="name"
			>{state.statusCode === 404
				? locale.notFound()
				: (state.error?.description ?? locale.notFound())}</span
		>
	{/if}
{/snippet}

<MapPanel
	onClose={() => state.handleClose(page.url.pathname)}
	nopadding
	modal={isDialog}
	dividedHeader={isDialog}
	{header}
>
	{#if isDialog}
		{#if state.alert}
			{@render children()}
		{:else if state.loading}
			<div class="loading-state"><SpinnerIcon /></div>
		{/if}
	{:else}
		<div class="alert-body">
			{#if state.alert}
				{@const alert = state.alert}

				<div class="tabs">
					<AlertTabs {alert} />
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
	.alert-body {
		--action-btn-bg: light-dark(#fff, var(--gray-8));
		--action-btn-hover-bg: light-dark(var(--gray-0), var(--gray-7));

		display: flex;
		flex-direction: column;
		gap: var(--space-sm);
		flex: 1;
		min-height: 0;
	}

	.padded {
		padding: 0 var(--space-sm);
	}

	.content {
		display: flex;
		flex-direction: column;
		gap: var(--space-sm);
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
		font-weight: 600;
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
