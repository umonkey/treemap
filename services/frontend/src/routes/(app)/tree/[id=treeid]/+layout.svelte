<script lang="ts">
	import { setContext } from 'svelte';
	import { page } from '$app/state';
	import SpinnerIcon from '$lib/icons/SpinnerIcon.svelte';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { formatSpecies } from '$lib/utils/trees';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { mapPoiStore } from '$lib/stores/mapPoi.svelte';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import QuickEdit from '$lib/components/QuickEdit.svelte';
	import ClipboardUploader from '$lib/components/photos/ClipboardUploader.svelte';
	import TreeTabs from './components/TreeTabs.svelte';
	import VoiceInputButton from './components/VoiceInputButton.svelte';
	import { activeTreeTab } from './components/TreeTabs.svelte.ts';
	import { TREE_CONTEXT_KEY, TreeLayoutState } from './layout.svelte.ts';

	const { children } = $props();

	const state = new TreeLayoutState();
	setContext(TREE_CONTEXT_KEY, state);

	const id = $derived(page.params.id as string);

	// The POI store appends this to tree URLs so map clicks keep the open tab.
	const tabSuffix = $derived(
		activeTreeTab(page.url.pathname, id, authStore.hasPermission('photo:read'))?.suffix ?? ''
	);

	$effect(() => {
		mapPoiStore.treeTab = tabSuffix;
	});

	// Separate, dependency-free effect: runs cleanup only when the tree sidebar
	// unmounts. Avoids a transient reset on every tab change.
	$effect(() => {
		return () => {
			mapPoiStore.treeTab = '';
		};
	});

	const metricTitle = $derived(
		page.url.pathname === routes.treeHeight(id)
			? locale.metricHeightTitle()
			: page.url.pathname === routes.treeDiameter(id)
				? locale.metricDiameterTitle()
				: page.url.pathname === routes.treeCircumference(id)
					? locale.metricCircumferenceTitle()
					: undefined
	);

	const dialogTitle = $derived(
		metricTitle ??
			(page.url.pathname === routes.treeEdit(id)
				? locale.editTree()
				: page.url.pathname === routes.treeEditSpecies(id)
					? locale.editSpeciesTitle()
					: page.url.pathname === routes.treeDead(id)
						? locale.deadTitle()
						: page.url.pathname === routes.treeDelete(id)
							? locale.deleteTreeTitle()
							: page.url.pathname === routes.treeReplace(id)
								? locale.replaceTitle()
								: undefined)
	);

	$effect(() => {
		return state.init();
	});

	$effect(() => {
		if (id) state.reload(id);
	});

	const title = $derived(
		state.tree
			? `${formatSpecies(state.tree.species)} — ${state.tree.address ?? 'address unknown'} — ${locale.appTitle()}`
			: `${locale.treeShortTitle()} — ${locale.appTitle()}`
	);
</script>

<svelte:head>
	<title>{title}</title>
</svelte:head>

{#snippet header()}
	{#if state.tree}
		{@const tree = state.tree}
		{#if dialogTitle}
			<span class="metric-title">{dialogTitle}</span>
		{:else}
			<span class="species">
				<QuickEdit url={routes.treeEditSpecies(id)}>{formatSpecies(tree.species)}</QuickEdit>
			</span>
		{/if}
	{:else if state.error || (state.statusCode !== undefined && state.statusCode !== 200)}
		<span
			>{state.statusCode === 404
				? locale.treeNotFound()
				: (state.error?.description ?? locale.treeNotFound())}</span
		>
	{/if}
{/snippet}

{#snippet actions()}
	{#if state.tree && activeTreeTab(page.url.pathname, id, authStore.hasPermission('photo:read'))}
		{@const tree = state.tree}
		<VoiceInputButton
			entityType="tree"
			entityId={tree.id}
			onApplied={() => state.reload(tree.id)}
		/>
	{/if}
{/snippet}

<MapPanel
	onClose={() => state.handleClose(page.url.pathname)}
	nopadding={!metricTitle}
	fixedHeight
	modal={!!dialogTitle}
	modalWidth={metricTitle ? 420 : 460}
	dividedHeader={!!dialogTitle}
	{header}
	{actions}
>
	{#if dialogTitle}
		{#if state.tree}
			{@render children()}
		{:else if state.loading}
			<div class="loading-state"><SpinnerIcon /></div>
		{/if}
	{:else}
		<div class="tree-body">
			{#if state.tree}
				{@const tree = state.tree}

				<div class="tabs">
					<TreeTabs {tree} observations={state.observations} />
				</div>

				<ClipboardUploader treeId={id} />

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
	.tree-body {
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

	.metric-title {
		min-width: 0;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.species {
		min-width: 0;
		font-style: italic;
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
